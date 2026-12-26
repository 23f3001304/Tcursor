use crate::export::gpu::device::{
    bind, draw_pipeline, layout, pass, tex_entry, texture, write_rect,
};
use crate::export::gpu::layer::Layer;

struct Sheet {
    tex: wgpu::Texture,
    bind: wgpu::BindGroup,
    rev: u64,
}

pub struct OverlayPass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    dims: (u32, u32),
    sheets: [Option<Sheet>; 2],
}

impl OverlayPass {
    pub fn new(device: &wgpu::Device, dims: (u32, u32)) -> Self {
        let layout = layout(
            device,
            "overlay",
            &[tex_entry(0, wgpu::ShaderStages::FRAGMENT)],
        );
        let pipeline = draw_pipeline(
            device,
            "overlay",
            include_str!("../shaders/overlay.wgsl"),
            &layout,
            super::FORMAT,
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        );
        Self {
            layout,
            pipeline,
            dims,
            sheets: [None, None],
        }
    }

    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        enc: &mut wgpu::CommandEncoder,
        onto: &wgpu::TextureView,
        layers: [&Layer; 2],
    ) {
        for (sheet, layer) in self.sheets.iter_mut().zip(layers) {
            let Some(rect) = layer.rect() else {
                continue;
            };
            let s = sheet.get_or_insert_with(|| {
                let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
                let tex = texture(device, "layer", self.dims, 1, super::FORMAT, usage);
                let view = tex.create_view(&Default::default());
                let r = vec![wgpu::BindingResource::TextureView(&view)];
                Sheet {
                    bind: bind(device, &self.layout, r),
                    tex,
                    rev: 0,
                }
            });
            if s.rev != layer.rev() {
                write_rect(queue, &s.tex, layer.px(), self.dims.0 * 4, rect, 4);
                s.rev = layer.rev();
            }
            let [x0, y0, x1, y1] = rect;
            let mut p = pass(enc, "overlay", onto, true);
            p.set_pipeline(&self.pipeline);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_scissor_rect(x0, y0, x1 - x0, y1 - y0);
            p.draw(0..3, 0..1);
        }
    }
}
