use super::pipes::HDR;
use super::rooms::Reg;
use super::shapes::Place;
use super::{Chain, Sources};
use crate::export::looks::plan::{Draw, Out, Plan};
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
        self.copy(enc, from.flat, &first.one[0], ("fs", HDR));
        first.shrink(enc, &mut self.pipes);
        let mut last = Arc::new(first);
        // What a scene was drawn over, for the join that follows it, the picture of a shape that will stand
        // inside another one, and the picture and the shapes from before a look for one object.
        let (mut under, mut inner): (Option<Arc<Reg>>, Option<Arc<Reg>>) = (None, None);
        let mut aside: Option<(Arc<Reg>, Vec<Place>)> = None;
        // The picture a written effect began with, when a later part of it asks for it.
        let mut was: Option<Arc<Reg>> = None;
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
                Draw::Aside { out } => {
                    aside = Some((last.clone(), casts.now.clone()));
                    match out {
                        Out::Nothing => {}
                        Out::OfWindow(nth) => self.hollow(enc, plan, nth, &casts),
                        Out::OfPicture(nth) => {
                            if let Some(shape) = casts.now.get(nth).and_then(Option::as_ref) {
                                shape.shrink(enc, &mut self.pipes);
                                let left = self.without(enc, &step.u, &last.all, &shape.all);
                                left.shrink(enc, &mut self.pipes);
                                last = Arc::new(left);
                            }
                        }
                    }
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
                _ => was.as_deref().filter(|_| step.keeps.asks),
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
            let to = Arc::new(to);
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
            self.give(done);
        }
        self.give(under);
        self.give(inner);
        self.give(was);
        self.casts_done(plan, casts);
        last
    }
}
