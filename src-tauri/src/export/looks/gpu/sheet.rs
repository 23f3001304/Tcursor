use super::pipes::SHEET;
use super::rooms::Reg;
use super::Chain;
use crate::export::gpu::device::{bind, pass, texture, write_rect};
use crate::export::looks::ink::pen::{Atlas, Ink};
use wgpu::util::DeviceExt;
use wgpu::{BindingResource, CommandEncoder, RenderPass, TextureUsages, TextureView};

fn clear<'e>(enc: &'e mut CommandEncoder, on: &TextureView) -> RenderPass<'e> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("look ink"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: on,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    })
}

impl Chain {
    // Words and shapes, drawn on a sheet of their own for the pass that lays them over the picture. `small`
    // makes its smaller copies too, for a pass that needs to know what lies around a point.
    pub(super) fn write(
        &mut self,
        enc: &mut CommandEncoder,
        ink: &Ink,
        at: usize,
        small: bool,
    ) -> Option<Reg> {
        let pipe = self.pipes.ink(ink.own.as_deref())?;
        self.letters(&ink.atlas);
        let sheet = self.sheet.take().unwrap_or_else(|| {
            Reg::new(&self.device, &self.pipes, &self.sampler, self.dims, SHEET)
        });
        let atlas = self.atlas.as_ref().map_or(&self.blank, |(_, v, _)| v);
        let pictures = self.atlas.as_ref().and_then(|(_, _, v)| v.as_ref());
        let main = self.main(at, atlas, pictures);
        let quads = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("look ink"),
                contents: bytemuck::cast_slice(&ink.quads),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let draw = |enc: &mut CommandEncoder, from: usize, to: usize| {
            let mut p = clear(enc, &sheet.one[0]);
            if to > from {
                p.set_pipeline(&pipe);
                p.set_bind_group(0, &main, &[]);
                p.set_vertex_buffer(0, quads.slice(..));
                p.draw(0..6, from as u32..to as u32);
            }
        };
        match ink.shots[..] {
            [] => draw(enc, 0, 0),
            [all] => draw(enc, 0, all),
            _ => self.smear(enc, &ink.shots, &sheet, &draw),
        }
        if small {
            sheet.shrink(enc, &mut self.pipes);
        }
        Some(sheet)
    }

    // The mean of all the pictures that a shutter sees one after the other. INVARIANT: they are added up where there is
    // room for fractions, or every one of them would be rounded.
    fn smear(
        &mut self,
        enc: &mut CommandEncoder,
        shots: &[usize],
        sheet: &Reg,
        draw: &dyn Fn(&mut CommandEncoder, usize, usize),
    ) {
        let Some(add) = self.pipes.add() else { return };
        let sum = self.rooms.take(&self.pipes, &self.sampler);
        let from = vec![
            BindingResource::TextureView(&sheet.one[0]),
            BindingResource::Sampler(&self.sampler),
        ];
        let from = bind(&self.device, &self.pipes.copying, from);
        let part = 1.0 / shots.len() as f64;
        clear(enc, &sum.one[0]);
        for (i, end) in shots.iter().enumerate() {
            draw(enc, if i == 0 { 0 } else { shots[i - 1] }, *end);
            let mut p = pass(enc, "look shot", &sum.one[0], true);
            p.set_pipeline(&add);
            p.set_blend_constant(wgpu::Color {
                r: part,
                g: part,
                b: part,
                a: part,
            });
            p.set_bind_group(0, &from, &[]);
            p.draw(0..3, 0..1);
        }
        self.copy(enc, &sum.one[0], &sheet.one[0], ("fs_mean", SHEET));
        self.rooms.give(sum);
    }

    fn letters(&mut self, a: &Atlas) {
        if self.atlas.as_ref().is_some_and(|(id, ..)| *id == a.id) {
            return;
        }
        let kept = |name, size: (u32, u32), data: &[u8], bytes: u32, format| {
            let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
            let tex = texture(&self.device, name, size, 1, format, usage);
            let all = [0, 0, size.0, size.1];
            write_rect(&self.queue, &tex, data, size.0 * bytes, all, bytes);
            tex.create_view(&Default::default())
        };
        let one = wgpu::TextureFormat::R8Unorm;
        let letters = kept("look letters", a.size, &a.data, 1, one);
        let p = &a.pictures;
        let pictures = (!p.data.is_empty()).then(|| kept("look emoji", p.size, &p.data, 4, SHEET));
        self.atlas = Some((a.id, letters, pictures));
    }
}
