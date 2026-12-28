use super::pipes::HDR;
use super::rooms::Reg;
use super::{Chain, Sources};
use crate::export::looks::plan::{Draw, Plan};
use std::sync::Arc;
use wgpu::{CommandEncoder, TextureView};

impl Chain {
    pub fn run(
        &mut self,
        enc: &mut CommandEncoder,
        plan: &Plan,
        from: Sources,
        camera: &mut dyn FnMut(&mut CommandEncoder, &TextureView),
    ) -> Arc<Reg> {
        self.cut_outs(enc, plan, from.cuts);
        let mut casts = self.casts(enc, plan, from.lays);
        let first = self.rooms.take(&self.pipes, &self.sampler);
        self.copy(enc, from.flat, &first.one[0], HDR);
        first.shrink(enc, &mut self.pipes);
        let mut last = Arc::new(first);
        // What a scene was drawn over, for the join that follows it, the picture of a shape that will stand
        // inside another one, and the picture and the shapes from before a look for one object.
        let (mut under, mut inner): (Option<Arc<Reg>>, Option<Arc<Reg>>) = (None, None);
        let mut aside: Option<(Arc<Reg>, Vec<Option<Arc<Reg>>>)> = None;
        let joins = plan.steps.iter().any(|s| s.draw == Draw::Join);
        for step in &plan.steps {
            if step.moves {
                self.carry(enc, step, from, &mut casts);
            }
            match step.draw {
                Draw::Camera => {
                    camera(enc, &last.one[0]);
                    last.shrink(enc, &mut self.pipes);
                    self.faces(enc, from.lays, &mut casts);
                    continue;
                }
                Draw::Hand | Draw::Keep => {
                    self.onto(enc, step, from, inner.as_ref().unwrap_or(&last));
                    continue;
                }
                Draw::Aside { hollow } => {
                    if let Some(nth) = hollow {
                        self.hollow(enc, plan, nth, &casts);
                    }
                    aside = Some((last.clone(), casts.now.clone()));
                    continue;
                }
                Draw::Only { .. } => {
                    if let Some(aside) = aside.take() {
                        self.part(enc, plan, step, &mut last, aside, &mut casts);
                    }
                    continue;
                }
                _ => {}
            }
            let to = self.rooms.take(&self.pipes, &self.sampler);
            let second = match step.draw {
                Draw::Join => under.as_deref(),
                _ => None,
            };
            let own = inner.as_ref().filter(|_| step.inner).unwrap_or(&last);
            if !self.step(enc, step, from, own, second, &to) {
                self.rooms.give(to);
                continue;
            }
            to.shrink(enc, &mut self.pipes);
            let to = Arc::new(to);
            let old = match step.inner {
                true => inner.replace(to),
                false => Some(std::mem::replace(&mut last, to)),
            };
            let done = match joins && !step.inner && step.draw == Draw::Scene {
                true => std::mem::replace(&mut under, old),
                false => old,
            };
            self.give(done);
        }
        self.give(under);
        self.give(inner);
        self.casts_done(plan, casts);
        last
    }
}
