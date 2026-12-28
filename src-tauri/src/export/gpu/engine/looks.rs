use super::alone::{face_numbers, window_dims, window_numbers};
use super::planes::Planes;
use super::uniforms::Uniforms;
use super::{GpuEngine, CAM, FORMAT, LIVE};
use crate::export::gpu::device::{entry_pipeline, pass, texture};
use crate::export::gpu::frame::{FrameIn, LooksIn, Nv12};
use crate::export::looks::gpu::pipes::HDR;
use crate::export::looks::gpu::rooms::Reg;
use crate::export::looks::gpu::{Chain, Sources};
use std::sync::Arc;
use wgpu::{BlendState, BufferUsages, CommandEncoder, TextureUsages, TextureView};

// What the engine needs for looks only, made when the first one comes.
pub struct LookPass {
    chain: Chain,
    camera: wgpu::RenderPipeline,
    numbers: wgpu::Buffer,
    // The same for the webcam's picture, which goes to the card together with the window.
    face: wgpu::Buffer,
    still: Planes,
    spare: Option<((u32, u32), TextureView)>,
}

impl LookPass {
    pub(super) fn forget_pasts(&mut self) {
        self.chain.forget_pasts();
    }
}

fn layers_of(l: &LooksIn) -> usize {
    // The webcam keeps its place in front of the cut-outs, also when nobody asks for it.
    let cuts = l.plan.cuts.len();
    l.stills.len() + (l.plan.face || cuts > 0) as usize + cuts
}

impl GpuEngine {
    fn look_pass(&self) -> LookPass {
        let source = include_str!("../shaders/composite.wgsl");
        let over = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let device = &self.device;
        let numbers = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<Uniforms>() as u64,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        LookPass {
            chain: Chain::new(device, &self.queue, self.dims),
            camera: entry_pipeline(
                device,
                ("camera", "fs_cam"),
                source,
                &self.layout,
                HDR,
                over,
            ),
            numbers: numbers("window"),
            face: numbers("webcam"),
            still: Planes::new(device, &self.mipper, (2, 2)),
            spare: None,
        }
    }

    // Draws a frame with looks. Says which of the two frames it ended on.
    pub(super) fn with_looks(
        &mut self,
        enc: &mut CommandEncoder,
        f: &FrameIn,
        l: &LooksIn,
    ) -> usize {
        let mut looks = self.looks.take().unwrap_or_else(|| self.look_pass());
        let done = self.looked(enc, f, l, &mut looks);
        looks.chain.finish(enc, done, &self.frames[0]);
        self.looks = Some(looks);
        self.older(enc, 0, l.after)
    }

    // Draws a frame that is not shown. With `keep` it is the picture the next change-over leaves.
    pub(super) fn hold_look(&mut self, f: &FrameIn, l: &LooksIn, keep: bool) {
        let mut looks = self.looks.take().unwrap_or_else(|| self.look_pass());
        let mut enc = self.device.create_command_encoder(&Default::default());
        let done = self.looked(&mut enc, f, l, &mut looks);
        self.queue.submit([enc.finish()]);
        self.sent();
        match keep {
            true => looks.chain.keep(done),
            false => looks.chain.give(Some(done)),
        }
        self.looks = Some(looks);
    }

    fn looked(
        &mut self,
        enc: &mut CommandEncoder,
        f: &FrameIn,
        l: &LooksIn,
        looks: &mut LookPass,
    ) -> Arc<Reg> {
        let (ow, oh) = self.dims;
        let dims = window_dims((f.screen.w, f.screen.h), l.stills.len());
        let alone = window_numbers(f, dims);
        let u = Uniforms::of(f, ow, oh);
        looks.chain.begin();
        let face = l.plan.face.then(|| face_numbers(f, dims)).flatten();
        if l.plan.window {
            self.stills(f, l, looks, dims);
        }
        self.load(
            enc,
            f,
            &u,
            if l.plan.window {
                alone.live_levels()
            } else {
                1
            },
            face.as_ref().map(Uniforms::live_levels),
        );
        self.bindings();
        self.overlay
            .load(&self.device, &self.queue, f.layers, l.plan.hand);
        if l.plan.window {
            self.window(enc, l, looks, dims, &alone);
        }
        if let Some(u) = &face {
            self.face(enc, l, looks, dims, u);
        }
        let sea = looks.chain.sea(enc, &l.plan.seas, &self.bg_view);
        let wall = sea.as_deref().unwrap_or(&self.bg_view);
        let own = sea
            .is_some()
            .then(|| self.binding(wall, &self.pictures[LIVE], &self.ubuf));
        let with = own.as_ref().or(self.bind.as_ref()).expect("bound above");
        self.compose(enc, with, &self.frames[0]);
        let last = self.older(enc, 0, f.fx);
        let [lays, cuts] = super::shapes::lays(f, l);
        if !cuts.is_empty() {
            // What lay there before is gone.
            let room = looks.chain.window(dims, layers_of(l));
            room.stills.truncate(l.stills.len());
        }
        let from = Sources {
            flat: &self.frames[last],
            wall,
            hand: f.layers[1].rect().and_then(|_| self.overlay.view(1)),
            lays: &lays,
            cuts: &cuts,
        };
        let (camera, bound) = (&looks.camera, self.bind.as_ref().expect("bound above"));
        looks.chain.run(enc, l.plan, from, &mut |enc, onto| {
            let mut p = pass(enc, "camera", onto, true);
            p.set_pipeline(camera);
            p.set_bind_group(0, bound, &[]);
            p.draw(0..3, 0..1);
        })
    }

    // The window as it is now, with the clip's own effects on it.
    fn window(
        &self,
        enc: &mut CommandEncoder,
        l: &LooksIn,
        looks: &mut LookPass,
        dims: (u32, u32),
        u: &Uniforms,
    ) {
        self.queue
            .write_buffer(&looks.numbers, 0, bytemuck::bytes_of(u));
        let with = self.binding(&self.bg_view, &self.pictures[LIVE], &looks.numbers);
        if !l.on_window.is_empty() && looks.spare.as_ref().map(|s| s.0) != Some(dims) {
            let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
            let t = texture(&self.device, "look spare", dims, 1, FORMAT, usage);
            looks.spare = Some((dims, t.create_view(&Default::default())));
        }
        let top = looks.chain.window(dims, layers_of(l)).top(0);
        let spare = looks.spare.as_ref().map_or(top, |s| &s.1);
        // The last effect has to end on the window's own picture.
        let onto = |left: usize| if left % 2 == 0 { top } else { spare };
        let count = l.on_window.len();
        self.compose(enc, &with, onto(count));
        for (i, state) in l.on_window.iter().enumerate() {
            let left = count - i;
            self.fx.encode(enc, onto(left), onto(left - 1), dims, state);
        }
        looks.chain.window_done(enc, 0);
    }

    fn face(
        &self,
        enc: &mut CommandEncoder,
        l: &LooksIn,
        looks: &mut LookPass,
        dims: (u32, u32),
        u: &Uniforms,
    ) {
        self.queue
            .write_buffer(&looks.face, 0, bytemuck::bytes_of(u));
        let with = self.binding(&self.bg_view, &self.pictures[CAM], &looks.face);
        let layer = l.stills.len() + 1;
        let room = looks.chain.window(dims, layers_of(l));
        // A still that lay there before is gone.
        room.stills.truncate(l.stills.len());
        self.compose(enc, &with, room.top(layer));
        looks.chain.window_done(enc, layer);
    }

    // INVARIANT: each still goes to the card in a submission of its own. They share one set of
    // numbers and one staging lane with nothing else in between.
    fn stills(&mut self, f: &FrameIn, l: &LooksIn, looks: &mut LookPass, dims: (u32, u32)) {
        for (i, s) in l.stills.iter().enumerate() {
            let room = looks.chain.window(dims, layers_of(l));
            let key = (s.key, f.scene.src);
            if room.stills.get(i) == Some(&key) {
                continue;
            }
            room.stills.truncate(i);
            room.stills.push(key);
            let one = FrameIn {
                screen: Nv12 {
                    px: &s.px,
                    ..f.screen
                },
                clip: None,
                span: None,
                ..*f
            };
            let u = window_numbers(&one, dims);
            let size = (f.screen.w, f.screen.h);
            if looks.still.dims() != size {
                looks.still = Planes::new(&self.device, &self.mipper, size);
            }
            let mut enc = self.device.create_command_encoder(&Default::default());
            looks
                .still
                .load(&mut enc, &self.mipper, &s.px, u.live_levels());
            self.queue
                .write_buffer(&looks.numbers, 0, bytemuck::bytes_of(&u));
            let with = self.binding(&self.bg_view, &looks.still, &looks.numbers);
            let onto = looks.chain.window(dims, layers_of(l)).top(i + 1);
            self.compose(&mut enc, &with, onto);
            looks.chain.window_done(&mut enc, i + 1);
            self.queue.submit([enc.finish()]);
            looks.still.sent();
        }
    }
}

#[cfg(test)]
#[path = "looks_tests.rs"]
mod tests;
