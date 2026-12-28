use super::super::pipes::HDR;
use super::super::rooms::Reg;
use super::super::Chain;
use super::Casts;
use crate::export::gpu::device::FORMAT;
use crate::export::looks::plan::numbers::U;
use crate::export::looks::plan::Plan;
use wgpu::{CommandEncoder, TextureView};

// Takes an object out of a picture and closes the hole.
impl Chain {
    // What closing needs to know: what is left of the picture, and what the object lies on.
    fn around(
        &mut self,
        enc: &mut CommandEncoder,
        u: &U,
        pic: &TextureView,
        shape: &TextureView,
    ) -> Reg {
        let pics = [Some(pic), Some(shape), None];
        let ground = self.ground.take();
        let ground = ground
            .unwrap_or_else(|| Reg::new(&self.device, &self.pipes, &self.sampler, (1, 1), HDR));
        self.pass_over(enc, "fs_ground", u, pics, None, (&ground.one[0], HDR));
        self.ground = Some(ground);
        let left = self.only(enc, "fs_hole", u, pics, None);
        left.shrink(enc, &mut self.pipes);
        left
    }

    pub(super) fn without(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        pic: &TextureView,
        shape: Option<&TextureView>,
    ) -> Option<Reg> {
        let (u, shape) = (plan.flat.as_ref()?, shape?);
        let left = self.around(enc, u, pic, shape);
        let ground = self.ground.take();
        let pics = [Some(pic), Some(shape), Some(&left.all)];
        let to = self.only(enc, "fs_close", u, pics, ground.as_ref().map(|g| &g.all));
        self.ground = ground;
        self.rooms.give(left);
        Some(to)
    }

    // The same for the window's own picture, until `refill`.
    pub(in crate::export::looks::gpu) fn hollow(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        nth: usize,
        casts: &Casts,
    ) {
        let sheet = casts.sheets.get(nth).and_then(Option::as_ref);
        let (Some(sheet), Some(u)) = (sheet, plan.flat.as_ref()) else {
            return;
        };
        let Some(window) = self.window.take() else {
            return;
        };
        let kept = self.whole.take().filter(|r| r.dims == window.dims);
        let kept = kept.unwrap_or_else(|| {
            Reg::new(
                &self.device,
                &self.pipes,
                &self.sampler,
                window.dims,
                FORMAT,
            )
        });
        self.copy(enc, window.top(0), &kept.one[0], FORMAT);
        let left = self.around(enc, u, &kept.one[0], &sheet.all);
        let ground = self.ground.take();
        let pics = [Some(&kept.one[0]), Some(&sheet.all), Some(&left.all)];
        let (hand, to) = (ground.as_ref().map(|g| &g.all), (window.top(0), FORMAT));
        self.pass_over(enc, "fs_close", u, pics, hand, to);
        self.ground = ground;
        self.rooms.give(left);
        self.whole = Some(kept);
        self.window = Some(window);
        self.window_done(enc, 0);
    }

    pub(super) fn refill(&mut self, enc: &mut CommandEncoder) {
        let (Some(window), Some(kept)) = (self.window.take(), self.whole.take()) else {
            return;
        };
        self.copy(enc, &kept.one[0], window.top(0), FORMAT);
        self.whole = Some(kept);
        self.window = Some(window);
        self.window_done(enc, 0);
    }
}
