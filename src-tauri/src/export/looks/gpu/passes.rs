use super::pipes::Stand;
use super::rooms::Reg;
use super::{Chain, Sources};
use crate::export::gpu::device::{bind, pass};
use crate::export::looks::ink::pen::own::Own;
use crate::export::looks::plan::numbers::row;
use crate::export::looks::plan::{Draw, Step};
use wgpu::{BindingResource, CommandEncoder, TextureView};

impl Chain {
    pub(super) fn step(
        &mut self,
        enc: &mut CommandEncoder,
        s: &Step,
        from: Sources,
        last: &Reg,
        second: Option<&Reg>,
        to: &Reg,
    ) -> bool {
        let at = self.numbers(&s.u);
        // Words that a pass bends or lays on something are also seen from far away.
        let small = s.own.is_some() || matches!(s.draw, Draw::Fx { fx: "text", .. });
        let paper = s.ink.as_ref().and_then(|i| self.write(enc, i, at, small));
        // INVARIANT: without its smaller copies only the sheet itself may be seen: the others hold nothing.
        let sheet = paper
            .as_ref()
            .map(|r| if small { &r.all } else { &r.one[0] });
        let past = s.keeps.past.as_ref().and_then(|p| self.pasts.of(p));
        let hand = from.hand.unwrap_or(&self.blank);
        let main = self.main_with(
            at,
            [from.wall, hand],
            past.as_deref().unwrap_or(&self.blanks),
        );
        let before = self.before.take();
        let (a, b) = match (&before, s.two) {
            (Some(b), true) => (b, Some(&last.all)),
            _ => (last, second.map(|r| &r.all)),
        };
        let done = match s.draw {
            Draw::Mesh { mesh, verts, count } => {
                let second = sheet.or(b);
                let holds = s.u.0[row::SHADE][2] > 0.5;
                let stand = match (s.inner, holds) {
                    (true, _) => Stand::Inner,
                    (_, true) => Stand::Holds,
                    _ => Stand::Alone,
                };
                let shape = (mesh, stand, s.own.as_deref(), verts, count);
                self.shape(enc, &main, shape, [Some(&a.all), second], to)
            }
            Draw::Fx { fx, dabs, many } => {
                let pics = self.pictures([Some(&a.all), b, sheet]);
                let written = s.ink.as_ref().and_then(|i| i.own.as_deref());
                let own = s.own.as_deref().or(written);
                let pipe = self.pipes.fx(fx, own);
                let dots = if many > 0 {
                    self.pipes.dabs(dabs)
                } else {
                    None
                };
                pipe.map(|pipe| {
                    let mut p = pass(enc, fx, &to.one[0], false);
                    p.set_pipeline(&pipe);
                    p.set_bind_group(0, &main, &[]);
                    p.set_bind_group(1, &pics, &[]);
                    p.draw(0..3, 0..1);
                    if let Some(dots) = dots {
                        p.set_pipeline(&dots);
                        p.draw(0..6, 0..many);
                    }
                })
                .is_some()
            }
            Draw::Scene | Draw::Join => {
                let name = if s.draw == Draw::Join {
                    "fs_join"
                } else {
                    "fs_scene"
                };
                let pics = self.pictures([Some(&a.all), b, None]);
                self.pipes
                    .scene(name)
                    .map(|pipe| {
                        let mut p = pass(enc, name, &to.one[0], false);
                        p.set_pipeline(&pipe);
                        p.set_bind_group(0, &main, &[]);
                        p.set_bind_group(1, &pics, &[]);
                        p.draw(0..3, 0..1);
                    })
                    .is_some()
            }
            Draw::Camera | Draw::Hand | Draw::Keep => false,
        };
        self.before = before;
        self.sheet = paper.or(self.sheet.take());
        done
    }

    // Lays the pointer over the window's own picture, or puts a finished shape in its place.
    // INVARIANT: a pass cannot read the picture it draws on, so the window is not bound here.
    pub(super) fn onto(&mut self, enc: &mut CommandEncoder, s: &Step, from: Sources, last: &Reg) {
        let fs = if s.draw == Draw::Hand {
            "fs_hand"
        } else {
            "fs_keep"
        };
        let Some(pipe) = self.pipes.onto(fs) else {
            return;
        };
        let at = self.numbers(&s.u);
        let main = [
            self.numbers[at].as_entire_binding(),
            BindingResource::Sampler(&self.sampler),
            BindingResource::TextureView(from.wall),
            BindingResource::TextureView(&self.blanks),
            BindingResource::TextureView(from.hand.unwrap_or(&self.blank)),
            BindingResource::TextureView(&self.blue),
            BindingResource::TextureView(&self.blanks),
        ];
        let main = bind(&self.device, &self.pipes.main, main.into());
        let pics = self.pictures([Some(&last.all), None, None]);
        let Some(window) = &self.window else { return };
        let mut p = pass(enc, fs, window.top(0), true);
        let k = s.u.0[row::FLIP][3] as f64;
        p.set_pipeline(&pipe);
        p.set_blend_constant(wgpu::Color {
            r: k,
            g: k,
            b: k,
            a: k,
        });
        p.set_bind_group(0, &main, &[]);
        p.set_bind_group(1, &pics, &[]);
        p.draw(0..3, 0..1);
        drop(p);
        self.window_done(enc, 0);
    }

    fn shape(
        &mut self,
        enc: &mut CommandEncoder,
        main: &wgpu::BindGroup,
        (name, stand, own, verts, count): (&str, Stand, Option<&Own>, u32, u32),
        [a, b]: [Option<&TextureView>; 2],
        to: &Reg,
    ) -> bool {
        let Some([under, mesh, dark]) = self.pipes.mesh(name, stand, own) else {
            return false;
        };
        let light = self.pictures([a, b, None]);
        let (shadow, [colour, depth]) = self.rooms.space(&self.pipes, &self.sampler);
        {
            let mut p = pass(enc, "look shadow", &shadow.one[0], false);
            p.set_pipeline(&dark);
            p.set_bind_group(0, main, &[]);
            p.set_bind_group(1, &light, &[]);
            p.draw(0..verts, 0..count);
        }
        let r = [a, b, Some(&shadow.all)];
        let r = r.map(|v| BindingResource::TextureView(v.unwrap_or(&self.blank)));
        let pics = bind(&self.device, &self.pipes.pictures, r.into());
        shadow.shrink(enc, &mut self.pipes);
        let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("look shape"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: colour,
                resolve_target: Some(&to.one[0]),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        p.set_bind_group(0, main, &[]);
        p.set_bind_group(1, &pics, &[]);
        p.set_pipeline(&under);
        p.draw(0..3, 0..1);
        p.set_pipeline(&mesh);
        p.draw(0..verts, 0..count);
        true
    }
}
