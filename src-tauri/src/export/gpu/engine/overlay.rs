use crate::export::gpu::device::{
    bind, draw_pipeline, layout, pass, tex_entry, texture, write_rect,
};
use crate::export::gpu::layer::Layer;

struct Sheet {
    tex: wgpu::Texture,
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
    rev: u64,
    // Where the texture has anything in it. It can be more than the layer's own box.
    full: Option<[u32; 4]>,
}

fn both(a: Option<[u32; 4]>, b: [u32; 4]) -> [u32; 4] {
    match a {
        Some(a) => [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ],
        None => b,
    }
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

    // INVARIANT: with `clean` nothing is left outside the layer's box, so the whole sheet can be read
    // as a picture. Without it only the box is, which is enough for `draw` and costs less.
    pub fn load(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layers: [&Layer; 2],
        clean: bool,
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
                    view,
                    tex,
                    rev: 0,
                    full: None,
                }
            });
            let all = both(s.full, rect);
            let send = if clean { all } else { rect };
            if s.rev != layer.rev() || (clean && all != rect) {
                write_rect(queue, &s.tex, layer.px(), self.dims.0 * 4, send, 4);
                s.rev = layer.rev();
                s.full = Some(if clean { rect } else { all });
            }
        }
    }

    pub fn view(&self, at: usize) -> Option<&wgpu::TextureView> {
        self.sheets[at].as_ref().map(|s| &s.view)
    }

    pub fn draw(
        &self,
        enc: &mut wgpu::CommandEncoder,
        onto: &wgpu::TextureView,
        layers: [&Layer; 2],
        shown: [bool; 2],
    ) {
        for ((sheet, layer), shown) in self.sheets.iter().zip(layers).zip(shown) {
            let (Some(s), Some([x0, y0, x1, y1]), true) = (sheet, layer.rect(), shown) else {
                continue;
            };
            let mut p = pass(enc, "overlay", onto, true);
            p.set_pipeline(&self.pipeline);
            p.set_bind_group(0, &s.bind, &[]);
            p.set_scissor_rect(x0, y0, x1 - x0, y1 - y0);
            p.draw(0..3, 0..1);
        }
    }
}
