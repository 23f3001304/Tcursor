use super::super::passes::in_space;
use super::super::pipes::{Stand, SHAPE};
use super::super::rooms::Reg;
use super::super::{Chain, Sources};
use super::Casts;
use crate::export::gpu::device::bind;
use crate::export::looks::plan::numbers::row;
use crate::export::looks::plan::{Draw, Step};
use std::sync::Arc;
use wgpu::{BindingResource, CommandEncoder};

impl Chain {
    // A pass that puts the window somewhere takes the shapes on it along.
    pub(in crate::export::looks::gpu) fn carry(
        &mut self,
        enc: &mut CommandEncoder,
        step: &Step,
        from: Sources,
        casts: &mut Casts,
    ) {
        for i in 0..casts.sheets.len() {
            let Some(sheet) = casts.sheets[i].take() else {
                continue;
            };
            let bare = step.u.0[row::PICS][2] > 0.5;
            let gone = match step.draw {
                Draw::Scene if step.inner => casts.inner[i].take(),
                Draw::Scene => {
                    let pics = [Some(&sheet.all), None, None];
                    let next = (!bare).then(|| self.only(enc, "fs_flat", &step.u, pics, None));
                    let was = std::mem::replace(&mut casts.now[i], next.map(Arc::new));
                    std::mem::replace(&mut casts.under[i], was)
                }
                Draw::Mesh { .. } => {
                    let next = self.cast(enc, step, from, &sheet).map(Arc::new);
                    let place = match step.inner {
                        true => &mut casts.inner[i],
                        false => &mut casts.now[i],
                    };
                    std::mem::replace(place, next)
                }
                Draw::Fx { .. } => {
                    let now = casts.now[i].as_ref().map(|r| &r.all);
                    let next =
                        self.only(enc, "fs_card", &step.u, [Some(&sheet.all), now, None], None);
                    casts.now[i].replace(Arc::new(next))
                }
                Draw::Join => {
                    let [now, under] =
                        [&casts.now[i], &casts.under[i]].map(|p| p.as_ref().map(|r| &r.all));
                    let next = self.only(enc, "fs_between", &step.u, [now, under, None], None);
                    casts.now[i].replace(Arc::new(next))
                }
                Draw::Keep => {
                    let inner = casts.inner[i].clone();
                    self.over(
                        enc,
                        step,
                        [None, inner.as_ref().map(|r| &r.all)],
                        &sheet.one[0],
                        SHAPE,
                    );
                    sheet.shrink(enc, &mut self.pipes);
                    None
                }
                _ => None,
            };
            self.give(gone);
            casts.sheets[i] = Some(sheet);
        }
    }

    // A shape in space, seen only where the object lies on it.
    fn cast(
        &mut self,
        enc: &mut CommandEncoder,
        s: &Step,
        from: Sources,
        sheet: &Reg,
    ) -> Option<Reg> {
        let Draw::Mesh { mesh, verts, count } = s.draw else {
            return None;
        };
        let pipe = self.pipes.cast(mesh, Stand::of(s), s.own.as_deref())?;
        let at = self.numbers(&s.u);
        let main = self.main(at, from.wall, None);
        let pics = [from.flat, &self.blank, &sheet.all].map(BindingResource::TextureView);
        let pics = bind(&self.device, &self.pipes.pictures, pics.into());
        let to = self.rooms.take(&self.pipes, &self.sampler);
        let (_, space) = self.rooms.space(&self.pipes, &self.sampler);
        let mut p = in_space(enc, space, &to, wgpu::Color::TRANSPARENT);
        p.set_pipeline(&pipe);
        p.set_bind_group(0, &main, &[]);
        p.set_bind_group(1, &pics, &[]);
        p.draw(0..verts, 0..count);
        drop(p);
        Some(to)
    }
}
