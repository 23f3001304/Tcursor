use super::super::rooms::Reg;
use super::super::Chain;
use super::{Casts, Place};
use crate::export::looks::plan::only::Why;
use crate::export::looks::plan::{Draw, Plan, Step};
use std::sync::Arc;
use wgpu::CommandEncoder;

impl Chain {
    // Leaves what was drawn since `Aside` in the shape of its object alone, or everywhere but there. The picture
    // before it and where the shapes were then come in as `aside`.
    pub(in crate::export::looks::gpu) fn part(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        step: &Step,
        last: &mut Arc<Reg>,
        (before, were): (Arc<Reg>, Vec<Place>),
        casts: &mut Casts,
    ) {
        let Draw::Only { nth, rest, why } = step.draw else {
            return;
        };
        let old_place = were.get(nth).cloned().flatten();
        let after = std::mem::replace(&mut casts.now, were);
        for (i, place) in casts.now.iter_mut().enumerate() {
            if (i == nth) != rest {
                *place = after[i].clone();
            }
        }
        let shape = casts.now.get(nth).cloned().flatten();
        let moves = matches!(why, Why::Moves(_));
        for r in [&shape, &old_place].into_iter().flatten().filter(|_| moves) {
            r.shrink(enc, &mut self.pipes);
        }
        let shape = shape.as_ref().map(|r| &r.all);
        let old = self.before.clone();
        let old = old.filter(|_| rest && matches!(why, Why::Cut(_)));
        let to = match &old {
            // The object has left its place, so that place is closed first.
            None if moves && !rest => {
                let closed = old_place
                    .as_ref()
                    .map(|r| self.without(enc, &step.u, &before.all, &r.all));
                let under = closed.as_ref().map_or(&before.all, |r| &r.all);
                let to = self.only(
                    enc,
                    "fs_only",
                    &step.u,
                    [Some(&last.all), Some(under), shape],
                    None,
                );
                closed.into_iter().for_each(|r| self.rooms.give(r));
                to
            }
            None => {
                let pics = [Some(&last.all), Some(&before.all), shape];
                self.only(enc, "fs_only", &step.u, pics, None)
            }
            Some(old) => {
                let there = self.were.iter().find(|(s, _)| *s == plan.shapes[nth]);
                let there = there.and_then(|(_, r)| r.clone());
                let pics = [
                    Some(&last.all),
                    Some(&old.all),
                    there.as_ref().map(|r| &r.all),
                ];
                let kept = self.only(enc, "fs_stays", &step.u, pics, shape);
                let pics = [Some(&kept.all), Some(&before.all), shape];
                let done = self.only(enc, "fs_turns", &step.u, pics, None);
                self.rooms.give(kept);
                done
            }
        };
        to.shrink(enc, &mut self.pipes);
        let done = std::mem::replace(last, Arc::new(to));
        self.give(Some(done));
        self.give(Some(before));
        self.give(old_place);
        if moves && rest {
            self.refill(enc);
        }
        after.into_iter().for_each(|r| self.give(r));
    }
}
