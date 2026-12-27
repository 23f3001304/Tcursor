use super::pipes::SHEET;
use super::rooms::Reg;
use super::Chain;
use crate::export::gpu::device::{texture, write_rect};
use crate::export::looks::ink::pen::{Atlas, Ink};
use wgpu::util::DeviceExt;
use wgpu::{CommandEncoder, TextureUsages};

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
        let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("look ink"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &sheet.one[0],
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        if !ink.quads.is_empty() {
            p.set_pipeline(&pipe);
            p.set_bind_group(0, &main, &[]);
            p.set_vertex_buffer(0, quads.slice(..));
            p.draw(0..6, 0..ink.quads.len() as u32);
        }
        drop(p);
        if small {
            sheet.shrink(enc, &mut self.pipes);
        }
        Some(sheet)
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
