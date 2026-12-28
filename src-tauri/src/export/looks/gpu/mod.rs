mod blue;
mod passes;
mod pasts;
pub mod pipes;
pub mod rooms;
mod sheet;

use crate::export::gpu::device::{bind, pass, texture, FORMAT};
use crate::export::looks::plan::numbers::U;
use crate::export::looks::plan::{Draw, Plan};
use blue::blue;
use pasts::Pasts;
use pipes::{Pipes, HDR, SHEET};
use rooms::{Reg, Rooms, Window};
use std::sync::Arc;
use wgpu::{BindingResource, CommandEncoder, TextureUsages, TextureView};

// The pictures a frame's passes start from.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub flat: &'a TextureView,
    pub wall: &'a TextureView,
    pub hand: Option<&'a TextureView>,
}

// Runs a plan: one pass after the other, each over the picture the last one left.
pub struct Chain {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    dims: (u32, u32),
    sampler: wgpu::Sampler,
    pub pipes: Pipes,
    rooms: Rooms,
    numbers: Vec<wgpu::Buffer>,
    used: usize,
    window: Option<Window>,
    before: Option<Reg>,
    seas: [Option<Arc<TextureView>>; 2],
    sheet: Option<Reg>,
    // The letters by the number of their atlas, and the emoji among them.
    atlas: Option<(u32, TextureView, Option<TextureView>)>,
    blank: TextureView,
    blanks: TextureView,
    blue: TextureView,
    pasts: Pasts,
}

const PICTURE: TextureUsages =
    TextureUsages::TEXTURE_BINDING.union(TextureUsages::RENDER_ATTACHMENT);

impl Chain {
    pub fn new(device: &Arc<wgpu::Device>, queue: &Arc<wgpu::Queue>, dims: (u32, u32)) -> Chain {
        let filter = wgpu::FilterMode::Linear;
        let blank = texture(device, "look blank", (1, 1), 1, SHEET, PICTURE);
        Chain {
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("look"),
                mag_filter: filter,
                min_filter: filter,
                mipmap_filter: filter,
                anisotropy_clamp: 16,
                ..Default::default()
            }),
            pipes: Pipes::new(device),
            rooms: Rooms::new(device, dims),
            numbers: Vec::new(),
            used: 0,
            window: None,
            before: None,
            seas: [None, None],
            sheet: None,
            atlas: None,
            blanks: blank.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            blank: blank.create_view(&Default::default()),
            blue: blue(device, queue),
            pasts: Pasts::new(device, dims),
            dims,
            device: device.clone(),
            queue: queue.clone(),
        }
    }

    // INVARIANT: call this once for every encoder. The numbers of its passes are written when it is
    // submitted, so two passes of one encoder must never share a buffer.
    pub fn begin(&mut self) {
        self.used = 0;
        self.pasts.next();
    }

    // The window's own picture, big enough for `dims` and as many stills. Says if it is a new one.
    pub fn window(&mut self, dims: (u32, u32), stills: usize) -> &mut Window {
        let near = |a: u32, b: u32| a.abs_diff(b) * 100 <= b;
        let fits =
            |w: &Window| near(w.dims.0, dims.0) && near(w.dims.1, dims.1) && w.layers() > stills;
        if !self.window.as_ref().is_some_and(fits) {
            self.window = Some(Window::new(&self.device, dims, stills as u32 + 1));
        }
        self.window.as_mut().expect("made above")
    }

    pub fn window_done(&mut self, enc: &mut CommandEncoder, layer: usize) {
        if let Some(w) = &self.window {
            w.shrink(&self.device, enc, &mut self.pipes, &self.sampler, layer);
        }
    }

    fn numbers(&mut self, u: &U) -> usize {
        if self.numbers.len() == self.used {
            self.numbers
                .push(self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("look"),
                    size: std::mem::size_of::<U>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
        }
        let at = self.used;
        self.queue
            .write_buffer(&self.numbers[at], 0, bytemuck::bytes_of(u));
        self.used += 1;
        at
    }

    fn main(&self, at: usize, wall: &TextureView, hand: Option<&TextureView>) -> wgpu::BindGroup {
        self.main_with(at, [wall, hand.unwrap_or(&self.blank)], &self.blanks)
    }

    fn main_with(
        &self,
        at: usize,
        [wall, hand]: [&TextureView; 2],
        past: &TextureView,
    ) -> wgpu::BindGroup {
        let window = self.window.as_ref().map_or(&self.blanks, |w| &w.all);
        let r = vec![
            self.numbers[at].as_entire_binding(),
            BindingResource::Sampler(&self.sampler),
            BindingResource::TextureView(wall),
            BindingResource::TextureView(window),
            BindingResource::TextureView(hand),
            BindingResource::TextureView(&self.blue),
            BindingResource::TextureView(past),
        ];
        bind(&self.device, &self.pipes.main, r)
    }

    fn pictures(&self, p: [Option<&TextureView>; 3]) -> wgpu::BindGroup {
        let r = p.map(|v| BindingResource::TextureView(v.unwrap_or(&self.blank)));
        bind(&self.device, &self.pipes.pictures, r.into())
    }

    // The moving sea takes the wallpaper's place, for the flat picture too. Several of them lie one
    // over the other, on two pictures in turn, because a pass cannot read what it draws on.
    pub fn sea(
        &mut self,
        enc: &mut CommandEncoder,
        all: &[Box<U>],
        wall: &TextureView,
    ) -> Option<Arc<TextureView>> {
        let mut last: Option<Arc<TextureView>> = None;
        for (i, u) in all.iter().enumerate() {
            let to = self.seas[i % 2].take().unwrap_or_else(|| {
                let t = texture(&self.device, "look sea", self.dims, 1, FORMAT, PICTURE);
                Arc::new(t.create_view(&Default::default()))
            });
            let at = self.numbers(u);
            let under = last.as_deref().unwrap_or(wall);
            let (main, none) = (self.main(at, under, None), self.pictures([None; 3]));
            if let Some(pipe) = self.pipes.sea() {
                let mut p = pass(enc, "sea", &to, false);
                p.set_pipeline(&pipe);
                p.set_bind_group(0, &main, &[]);
                p.set_bind_group(1, &none, &[]);
                p.draw(0..3, 0..1);
            }
            self.seas[i % 2] = Some(to.clone());
            last = Some(to);
        }
        last
    }

    fn copy(
        &mut self,
        enc: &mut CommandEncoder,
        from: &TextureView,
        to: &TextureView,
        (fs, format): (&'static str, wgpu::TextureFormat),
    ) {
        let Some(pipe) = self.pipes.copy(fs, format) else {
            return;
        };
        let r = vec![
            BindingResource::TextureView(from),
            BindingResource::Sampler(&self.sampler),
        ];
        let g = bind(&self.device, &self.pipes.copying, r);
        let mut p = pass(enc, "look copy", to, false);
        p.set_pipeline(&pipe);
        p.set_bind_group(0, &g, &[]);
        p.draw(0..3, 0..1);
    }

    // The picture a pass leaves, in the frame's own format.
    pub fn finish(&mut self, enc: &mut CommandEncoder, last: Reg, to: &TextureView) {
        self.copy(enc, &last.one[0], to, ("fs_last", FORMAT));
        self.rooms.give(last);
    }

    // Keeps the picture a change-over starts from.
    pub fn keep(&mut self, r: Reg) {
        if let Some(old) = self.before.replace(r) {
            self.rooms.give(old);
        }
    }

    pub fn run(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        from: Sources,
        camera: &mut dyn FnMut(&mut CommandEncoder, &TextureView),
    ) -> Reg {
        let mut last = self.rooms.take(&self.pipes, &self.sampler);
        self.copy(enc, from.flat, &last.one[0], ("fs", HDR));
        last.shrink(enc, &mut self.pipes);
        // What a scene was drawn over, for the join that follows it, and the picture of a shape that
        // will stand inside another one.
        let (mut under, mut inner): (Option<Reg>, Option<Reg>) = (None, None);
        // The picture a written effect began with, when a later part of it asks for it.
        let mut was: Option<Reg> = None;
        let joins = plan.steps.iter().any(|s| s.draw == Draw::Join);
        for step in &plan.steps {
            match step.draw {
                Draw::Camera => {
                    camera(enc, &last.one[0]);
                    last.shrink(enc, &mut self.pipes);
                    continue;
                }
                Draw::Hand | Draw::Keep => {
                    self.onto(enc, step, from, inner.as_ref().unwrap_or(&last));
                    continue;
                }
                _ => {}
            }
            let to = self.rooms.take(&self.pipes, &self.sampler);
            let second = match step.draw {
                Draw::Join => under.as_ref(),
                _ => was.as_ref().filter(|_| step.keeps.asks),
            };
            if let Some(past) = step.keeps.past.filter(|_| step.keeps.begins) {
                self.remember(enc, &past, &last);
            }
            let own = inner.as_ref().filter(|_| step.inner).unwrap_or(&last);
            if !self.step(enc, step, from, own, second, &to) {
                self.rooms.give(to);
                continue;
            }
            to.shrink(enc, &mut self.pipes);
            let old = match step.inner {
                true => inner.replace(to),
                false => Some(std::mem::replace(&mut last, to)),
            };
            let done = match joins && !step.inner && step.draw == Draw::Scene {
                true => std::mem::replace(&mut under, old),
                false => old,
            };
            let done = match step.keeps.leaves {
                true => std::mem::replace(&mut was, done),
                false => done,
            };
            done.into_iter().for_each(|r| self.rooms.give(r));
        }
        let left = under.into_iter().chain(inner).chain(was);
        left.for_each(|r| self.rooms.give(r));
        last
    }
}
