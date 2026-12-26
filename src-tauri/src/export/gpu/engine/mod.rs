mod lane;
mod overlay;
mod planes;
pub mod readback;
mod uniforms;

use self::lane::{Lane, Rows};
use self::overlay::OverlayPass;
use self::planes::{Mipper, Planes};
use self::readback::{target, Packer};
use self::uniforms::Uniforms;
use crate::export::fx::fx_gpu::FxPass;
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

    fn load(&mut self, enc: &mut wgpu::CommandEncoder, f: &FrameIn, u: &Uniforms) {
        let dims = (f.screen.w, f.screen.h);
        let mut wanted = vec![(LIVE, dims, f.screen.px, u.live_levels())];
        if let Some(o) = f.clip.filter(|o| o.live < 0.999) {
            wanted.push((CLIP, dims, o.px, u.live_levels()));
        }
        if let Some(o) = f.span.filter(|o| o.live < 0.999) {
            wanted.push((SPAN, dims, o.px, u.span_levels()));
        }
        if let Some(c) = f.webcam.filter(|_| u.shape[3] > 0.001) {
            wanted.push((CAM, (c.w, c.h), c.px, u.cam_levels()));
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

    fn bindings(&mut self) {
        if self.bind.is_some() {
            return;
        }
        let mut r = vec![wgpu::BindingResource::TextureView(&self.bg_view)];
        for p in &self.pictures {
            r.extend(p.views().map(wgpu::BindingResource::TextureView));
        }
        r.push(wgpu::BindingResource::Sampler(&self.sampler));
        r.push(self.ubuf.as_entire_binding());
        self.bind = Some(bind(&self.device, &self.layout, r));
    }
}

impl FrameEngine for GpuEngine {
    fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered> {
        let u = Uniforms::of(f, self.dims.0, self.dims.1);
        let mut enc = self.device.create_command_encoder(&Default::default());
        self.load(&mut enc, f, &u);
        self.bindings();
        {
            let mut p = pass(&mut enc, "composite", &self.frames[0], false);
            p.set_pipeline(&self.pipeline);
            p.set_bind_group(0, self.bind.as_ref().expect("bound above"), &[]);
            p.draw(0..3, 0..1);
        }
        let mut last = 0;
        for state in f.fx {
            let (on, to) = (&self.frames[last], &self.frames[1 - last]);
            self.fx.encode(&mut enc, on, to, self.dims, state);
            last = 1 - last;
        }
        self.overlay.draw(
            &self.device,
            &self.queue,
            &mut enc,
            &self.frames[last],
            f.layers,
        );
        if self.packers[last].as_ref().map(Packer::want) != Some(want) {
            let p = Packer::new(&self.device, &self.frames[last], self.dims, want);
            self.packers[last] = Some(p);
        }
        let packer = self.packers[last].as_ref().expect("made above");
        let pending = packer.submit(&self.device, &self.queue, enc)?;
        self.pictures.iter_mut().for_each(Planes::sent);
        self.bg_lane.sent();
        Ok(Rendered::Gpu(pending))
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
