mod blue;
mod passes;
mod pasts;
pub mod pipes;
pub mod rooms;
mod run;
pub mod shapes;
mod sheet;

use crate::export::gpu::device::{bind, pass, texture, FORMAT};
use crate::export::looks::plan::numbers::U;
use crate::export::looks::plan::only::Shape;
use blue::blue;
use pasts::Pasts;
use pipes::{Pipes, SHEET};
use rooms::{Reg, Rooms, Window};
use shapes::{Found, Lay};
use std::sync::Arc;
use wgpu::{BindingResource, CommandEncoder, TextureUsages, TextureView};

// The pictures a frame's passes start from.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub flat: &'a TextureView,
    pub wall: &'a TextureView,
    pub hand: Option<&'a TextureView>,
    // The plan's objects in its order.
    pub lays: &'a [Option<Lay>],
    // The same for what its drawings cut out.
    pub cuts: &'a [Option<Lay>],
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
    before: Option<Arc<Reg>>,
    seas: [Option<Arc<TextureView>>; 2],
    sheet: Option<Reg>,
    // The letters by the number of their atlas, and the emoji among them.
    atlas: Option<(u32, TextureView, Option<TextureView>)>,
    blank: TextureView,
    blanks: TextureView,
    found: Vec<Found>,
    sheets: Vec<Reg>,
    // Where the objects were at the end of the last picture, and in the one a change-over starts from.
    left: Vec<(Shape, Option<Arc<Reg>>)>,
    were: Vec<(Shape, Option<Arc<Reg>>)>,
    // The window's own picture while an object is missing on it.
    whole: Option<Reg>,
    // One point: the colour that an object lies on.
    ground: Option<Reg>,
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
            found: Vec::new(),
            sheets: Vec::new(),
            left: Vec::new(),
            were: Vec::new(),
            whole: None,
            ground: None,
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

    // INVARIANT: a pass cannot read a picture that it draws on, so one that draws on the window has to do without it.
    fn main_without_window(&self, at: usize, hand: Option<&TextureView>) -> wgpu::BindGroup {
        let r = vec![
            self.numbers[at].as_entire_binding(),
            BindingResource::Sampler(&self.sampler),
            BindingResource::TextureView(&self.blank),
            BindingResource::TextureView(&self.blanks),
            BindingResource::TextureView(hand.unwrap_or(&self.blank)),
            BindingResource::TextureView(&self.blue),
            BindingResource::TextureView(&self.blanks),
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
    pub fn finish(&mut self, enc: &mut CommandEncoder, last: Arc<Reg>, to: &TextureView) {
        self.copy(enc, &last.one[0], to, ("fs_last", FORMAT));
        self.give(Some(last));
    }

    // Keeps the picture a change-over starts from.
    pub fn keep(&mut self, r: Arc<Reg>) {
        let old = self.before.replace(r);
        self.give(old);
        let left = std::mem::take(&mut self.left);
        let old = std::mem::replace(&mut self.were, left);
        old.into_iter().for_each(|(_, r)| self.give(r));
    }
}
