// The shapes of objects on the graphics card: laid on the window, taken along wherever it goes, and used to keep an
// effect inside or outside of them.
mod carry;
mod hole;
mod lay;
mod part;

use super::pipes::HDR;
use super::rooms::Reg;
use super::Chain;
use crate::export::gpu::device::pass;
use crate::export::looks::plan::numbers::U;
use crate::export::looks::plan::only::Shape;
use crate::export::looks::plan::Plan;
use std::sync::Arc;
use wgpu::{CommandEncoder, TextureFormat, TextureView};

// One object of a frame: the numbers that lay its shape where it belongs, and the shape itself when it is more
// than a box.
pub struct Lay {
    pub u: Box<U>,
    pub sheet: Option<Points>,
    // How large it is kept on the window. None for one in the webcam's panel.
    pub on_window: Option<(u32, u32)>,
}

// A shape point by point: which one it is, its size, and the points.
pub type Points = ((u64, u32), (u32, u32), Arc<Vec<u8>>);

// A shape on the graphics card.
pub struct Found {
    key: (u64, u32),
    on: Reg,
}

pub(super) type Place = Option<Arc<Reg>>;

// Where the objects are in the picture as it stands now, and on the window's own picture. They go through the
// same steps as the window: `under` is where they were before a scene that a join follows, `inner` where they
// are on a shape that will stand inside another one.
#[derive(Default)]
pub struct Casts {
    pub now: Vec<Place>,
    under: Vec<Place>,
    inner: Vec<Place>,
    sheets: Vec<Option<Reg>>,
}

// What a pass of `only.wgsl` draws on.
pub(super) type Onto<'a> = (&'a TextureView, TextureFormat);

impl Chain {
    pub(in crate::export::looks::gpu) fn give(&mut self, r: Place) {
        if let Some(r) = r.and_then(|r| Arc::try_unwrap(r).ok()) {
            self.rooms.give(r);
        }
    }

    // One of the passes of `only.wgsl`. The window is not bound, so that it can be drawn on.
    fn pass_over(
        &mut self,
        enc: &mut CommandEncoder,
        fs: &'static str,
        u: &U,
        pics: [Option<&TextureView>; 3],
        hand: Option<&TextureView>,
        (to, format): Onto,
    ) {
        let Some(pipe) = self.pipes.only(fs, format) else {
            return;
        };
        let at = self.numbers(u);
        let main = self.main_without_window(at, hand);
        let pics = self.pictures(pics);
        let mut p = pass(enc, fs, to, false);
        p.set_pipeline(&pipe);
        p.set_bind_group(0, &main, &[]);
        p.set_bind_group(1, &pics, &[]);
        p.draw(0..3, 0..1);
    }

    // The same over the whole picture.
    fn only(
        &mut self,
        enc: &mut CommandEncoder,
        fs: &'static str,
        u: &U,
        pics: [Option<&TextureView>; 3],
        hand: Option<&TextureView>,
    ) -> Reg {
        let to = self.rooms.take(&self.pipes, &self.sampler);
        self.pass_over(enc, fs, u, pics, hand, (&to.one[0], HDR));
        to
    }

    // Everything a frame has drawn of the shapes can be used again. Where they were in the end is kept for a
    // change-over that starts from this picture.
    pub(in crate::export::looks::gpu) fn casts_done(&mut self, plan: &Plan, casts: Casts) {
        self.sheets = casts.sheets.into_iter().flatten().collect();
        for r in casts.under.into_iter().chain(casts.inner) {
            self.give(r);
        }
        let last = plan.shapes.iter().cloned().zip(casts.now).collect();
        let old: Vec<(Shape, Place)> = std::mem::replace(&mut self.left, last);
        old.into_iter().for_each(|(_, r)| self.give(r));
    }
}
