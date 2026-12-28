pub mod alone;
mod lane;
pub mod looks;
mod overlay;
mod planes;
pub mod readback;
mod shapes;
mod uniforms;

use self::lane::{Lane, Rows};
use self::looks::LookPass;
use self::overlay::OverlayPass;
use self::planes::{Mipper, Planes};
use self::readback::{target, Packer};
use self::uniforms::Uniforms;
use crate::export::fx::fx_gpu::FxPass;
use crate::export::fx::fx_state::FxState;
use crate::export::gpu::device::{
    bind, buffer_entry, draw_pipeline, layout, linear_sampler, pass, sampler_entry, shared_device,
    tex_entry, texture, FORMAT,
};
use crate::export::gpu::frame::{FrameEngine, FrameIn, Pixels, Rendered};
use std::sync::Arc;

const LIVE: usize = 0;
const CLIP: usize = 1;
const SPAN: usize = 2;
const CAM: usize = 3;

pub struct GpuEngine {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    dims: (u32, u32),
    sampler: wgpu::Sampler,
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    mipper: Mipper,
    pictures: [Planes; 4],
    bind: Option<wgpu::BindGroup>,
    bg: wgpu::Texture,
    bg_view: wgpu::TextureView,
    bg_lane: Lane,
    bg_rev: Option<u64>,
    ubuf: wgpu::Buffer,
    fx: FxPass,
    overlay: OverlayPass,
    frames: [wgpu::TextureView; 2],
    packers: [Option<Packer>; 2],
    looks: Option<LookPass>,
}

impl GpuEngine {
    pub fn new(ow: u32, oh: u32) -> Option<GpuEngine> {
        let (device, queue) = shared_device()?;
        let frag = wgpu::ShaderStages::FRAGMENT;
        let mut entries: Vec<_> = (0..9).map(|b| tex_entry(b, frag)).collect();
        entries.push(sampler_entry(9));
        entries.push(buffer_entry(10, frag, wgpu::BufferBindingType::Uniform));
        let layout = layout(&device, "composite", &entries);
        let source = include_str!("../shaders/composite.wgsl");
        let pipeline = draw_pipeline(&device, "composite", source, &layout, FORMAT, None);
        let mipper = Mipper::new(&device);
        let bg_use = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let bg = texture(&device, "bg", (ow, oh), 1, FORMAT, bg_use);
        let ubuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("composite"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Some(GpuEngine {
            sampler: linear_sampler(&device),
            pictures: std::array::from_fn(|_| Planes::new(&device, &mipper, (2, 2))),
            bind: None,
            bg_view: bg.create_view(&Default::default()),
            bg_lane: Lane::new(&device, &[bg_rows((ow, oh))]),
            bg,
            bg_rev: None,
            ubuf,
            fx: FxPass::new(&device, &queue),
            overlay: OverlayPass::new(&device, (ow, oh)),
            frames: [target(&device, (ow, oh)), target(&device, (ow, oh))],
            packers: [None, None],
            looks: None,
            dims: (ow, oh),
            layout,
            pipeline,
            mipper,
            device,
            queue,
        })
    }

    fn picture(&mut self, at: usize, dims: (u32, u32)) {
        if self.pictures[at].dims() != dims {
            self.pictures[at] = Planes::new(&self.device, &self.mipper, dims);
            self.bind = None;
        }
    }

    // `face`: how many smaller copies of the webcam are needed besides those of its own panel, if any.
    fn load(
        &mut self,
        enc: &mut wgpu::CommandEncoder,
        f: &FrameIn,
        u: &Uniforms,
        least: u32,
        face: Option<u32>,
    ) {
        let dims = (f.screen.w, f.screen.h);
        let live = u.live_levels().max(least);
        let mut wanted = vec![(LIVE, dims, f.screen.px, live)];
        if let Some(o) = f.clip.filter(|o| o.live < 0.999) {
            wanted.push((CLIP, dims, o.px, live));
        }
        if let Some(o) = f.span.filter(|o| o.live < 0.999) {
            wanted.push((SPAN, dims, o.px, u.span_levels().max(least)));
        }
        if let Some(c) = f.webcam.filter(|_| u.shape[3] > 0.001 || face.is_some()) {
            let levels = u.cam_levels().max(face.unwrap_or(1));
            wanted.push((CAM, (c.w, c.h), c.px, levels));
        }
        for (at, dims, px, levels) in wanted {
            self.picture(at, dims);
            self.pictures[at].load(enc, &self.mipper, px, levels);
        }
        let (ow, oh) = self.dims;
        let size = (ow * oh * 4) as usize;
        if self.bg_rev != Some(f.bg_rev) && f.bg.len() >= size {
            let rows = bg_rows(self.dims);
            self.bg_lane.send(enc, &[(&self.bg, &f.bg[..size], rows)]);
            self.bg_rev = Some(f.bg_rev);
        }
        self.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(u));
    }

    fn binding(
        &self,
        bg: &wgpu::TextureView,
        live: &Planes,
        numbers: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        let mut r = vec![wgpu::BindingResource::TextureView(bg)];
        r.extend(live.views().map(wgpu::BindingResource::TextureView));
        for p in &self.pictures[1..] {
            r.extend(p.views().map(wgpu::BindingResource::TextureView));
        }
        r.push(wgpu::BindingResource::Sampler(&self.sampler));
        r.push(numbers.as_entire_binding());
        bind(&self.device, &self.layout, r)
    }

    fn bindings(&mut self) {
        if self.bind.is_none() {
            self.bind = Some(self.binding(&self.bg_view, &self.pictures[LIVE], &self.ubuf));
        }
    }

    fn compose(
        &self,
        enc: &mut wgpu::CommandEncoder,
        with: &wgpu::BindGroup,
        onto: &wgpu::TextureView,
    ) {
        let mut p = pass(enc, "composite", onto, false);
        p.set_pipeline(&self.pipeline);
        p.set_bind_group(0, with, &[]);
        p.draw(0..3, 0..1);
    }

    // Runs the clip's own effects from one of the two frames to the other. Says where it ended.
    fn older(&self, enc: &mut wgpu::CommandEncoder, mut last: usize, states: &[FxState]) -> usize {
        for state in states {
            let (on, to) = (&self.frames[last], &self.frames[1 - last]);
            self.fx.encode(enc, on, to, self.dims, state);
            last = 1 - last;
        }
        last
    }

    fn sent(&mut self) {
        self.pictures.iter_mut().for_each(Planes::sent);
        self.bg_lane.sent();
    }
}

impl FrameEngine for GpuEngine {
    fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered> {
        let mut enc = self.device.create_command_encoder(&Default::default());
        let last = match &f.looks {
            Some(l) => self.with_looks(&mut enc, f, l),
            None => {
                let u = Uniforms::of(f, self.dims.0, self.dims.1);
                self.load(&mut enc, f, &u, 1, None);
                self.bindings();
                self.overlay
                    .load(&self.device, &self.queue, f.layers, false);
                let with = self.bind.as_ref().expect("bound above");
                self.compose(&mut enc, with, &self.frames[0]);
                self.older(&mut enc, 0, f.fx)
            }
        };
        let hand = !f.looks.is_some_and(|l| l.plan.hand);
        let onto = &self.frames[last];
        self.overlay.draw(&mut enc, onto, f.layers, [true, hand]);
        if self.packers[last].as_ref().map(Packer::want) != Some(want) {
            let p = Packer::new(&self.device, &self.frames[last], self.dims, want);
            self.packers[last] = Some(p);
        }
        let packer = self.packers[last].as_ref().expect("made above");
        let pending = packer.submit(&self.device, &self.queue, enc)?;
        self.sent();
        Ok(Rendered::Gpu(pending))
    }

    fn hold(&mut self, f: &FrameIn) -> anyhow::Result<()> {
        if let Some(l) = &f.looks {
            self.hold_look(f, l, true);
        }
        Ok(())
    }

    fn glance(&mut self, f: &FrameIn) -> anyhow::Result<()> {
        if let Some(l) = &f.looks {
            self.hold_look(f, l, false);
        }
        Ok(())
    }

    fn forget_pasts(&mut self) {
        self.looks.iter_mut().for_each(LookPass::forget_pasts);
    }
}

fn bg_rows((ow, oh): (u32, u32)) -> Rows {
    Rows {
        bytes: ow * 4,
        count: oh,
        px_bytes: 4,
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
