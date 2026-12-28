use super::super::pipes::{HDR, SHAPE};
use super::super::rooms::Reg;
use super::super::Chain;
use super::{Casts, Found, Lay, Onto, Points};
use crate::export::gpu::device::{write_rect, FORMAT};
use crate::export::looks::plan::Plan;
use std::sync::Arc;
use wgpu::CommandEncoder;

const KEPT: usize = 12;

impl Chain {
    // INVARIANT: a shape that this frame has asked for keeps its texture, because everything is sent before the
    // first pass runs. The last used is at the end.
    fn found(&mut self, enc: &mut CommandEncoder, (key, size, px): &Points) -> usize {
        if let Some(at) = self.found.iter().position(|f| f.key == *key) {
            let one = self.found.remove(at);
            self.found.push(one);
            return self.found.len() - 1;
        }
        let room = self.found.len() >= KEPT;
        let old = self
            .found
            .first()
            .is_some_and(|f| room && f.on.dims == *size);
        let mut one = match old {
            true => self.found.remove(0),
            false => Found {
                key: *key,
                on: Reg::new(&self.device, &self.pipes, &self.sampler, *size, SHAPE),
            },
        };
        if room && !old {
            self.found.remove(0);
        }
        one.key = *key;
        let all = [0, 0, size.0, size.1];
        write_rect(&self.queue, &one.on.tex, px, size.0, all, 1);
        one.on.shrink(enc, &mut self.pipes);
        self.found.push(one);
        self.found.len() - 1
    }

    fn lay(&mut self, enc: &mut CommandEncoder, lay: &Lay, to: Onto) {
        let found = lay.sheet.as_ref().map(|s| self.found(enc, s));
        // Taken out for the pass, because it asks for the whole chain.
        let own = found.map(|i| self.found.remove(i));
        let pics = [own.as_ref().map(|f| &f.on.all), None, None];
        self.pass_over(enc, "fs_lay", &lay.u, pics, None, to);
        self.found.extend(own);
    }

    // A shape on a sheet of its own, with smaller copies. None for one in the webcam's panel.
    fn laid(&mut self, enc: &mut CommandEncoder, lay: &Lay) -> Option<Reg> {
        let dims = lay.on_window?;
        let kept = self.sheets.iter().position(|r| r.dims == dims);
        let sheet = match kept {
            Some(at) => self.sheets.swap_remove(at),
            None => Reg::new(&self.device, &self.pipes, &self.sampler, dims, SHAPE),
        };
        self.lay(enc, lay, (&sheet.one[0], SHAPE));
        sheet.shrink(enc, &mut self.pipes);
        Some(sheet)
    }

    // The shapes on the window, and where they are in the plain picture.
    pub(in crate::export::looks::gpu) fn casts(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        lays: &[Option<Lay>],
    ) -> Casts {
        let mut casts = Casts::default();
        for lay in lays {
            let sheet = lay.as_ref().and_then(|l| self.laid(enc, l));
            let flat = sheet.as_ref().zip(plan.flat.as_ref());
            let now = flat.map(|(r, u)| {
                Arc::new(self.only(enc, "fs_flat", u, [Some(&r.all), None, None], None))
            });
            casts.now.push(now);
            casts.under.push(None);
            casts.inner.push(None);
            casts.sheets.push(sheet);
        }
        casts
    }

    // The webcam is on the picture now, and with it whoever is in it.
    pub(in crate::export::looks::gpu) fn faces(
        &mut self,
        enc: &mut CommandEncoder,
        lays: &[Option<Lay>],
        casts: &mut Casts,
    ) {
        for (i, lay) in lays.iter().enumerate() {
            if let Some(l) = lay.as_ref().filter(|l| l.on_window.is_none()) {
                let to = self.rooms.take(&self.pipes, &self.sampler);
                self.lay(enc, l, (&to.one[0], HDR));
                casts.now[i] = Some(Arc::new(to));
            }
        }
    }

    // The objects that drawings show with nothing around them, as pictures behind all the others.
    pub(in crate::export::looks::gpu) fn cut_outs(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        lays: &[Option<Lay>],
    ) {
        let Some(u) = plan.flat.as_ref().filter(|_| !plan.cuts.is_empty()) else {
            return;
        };
        for (cut, lay) in plan.cuts.iter().zip(lays) {
            let sheet = lay.as_ref().and_then(|l| self.laid(enc, l));
            let Some(window) = self.window.take() else {
                return;
            };
            let shape = sheet.as_ref().map(|s| &s.all);
            let (from, to) = (window.top(cut.from), window.top(cut.nth));
            let pics = [None, Some(from), shape];
            self.pass_over(enc, "fs_alone", u, pics, None, (to, FORMAT));
            self.window = Some(window);
            self.window_done(enc, cut.nth);
            self.sheets.extend(sheet);
        }
    }
}
