use crate::export::gpu::device::{
    bind, draw_pipeline, layout, linear_sampler, pass, sampler_entry, tex_entry, texture,
};
use crate::export::gpu::engine::lane::{Lane, Rows};
use std::sync::Arc;
use wgpu::TextureFormat::{R8Unorm, Rg8Unorm};
use wgpu::TextureUsages;

pub struct Mipper {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    y: wgpu::RenderPipeline,
    c: wgpu::RenderPipeline,
}

impl Mipper {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = layout(
            device,
            "mip",
            &[tex_entry(0, wgpu::ShaderStages::FRAGMENT), sampler_entry(1)],
        );
        let make = |format| {
            let source = include_str!("../shaders/mip.wgsl");
            draw_pipeline(device, "mip", source, &layout, format, None)
        };
        Self {
            y: make(R8Unorm),
            c: make(Rg8Unorm),
            sampler: linear_sampler(device),
            layout,
        }
    }
}

struct Plane {
    tex: wgpu::Texture,
    all: wgpu::TextureView,
    levels: Vec<wgpu::TextureView>,
    steps: Vec<wgpu::BindGroup>,
}

impl Plane {
    fn new(
        device: &wgpu::Device,
        m: &Mipper,
        (w, h): (u32, u32),
        format: wgpu::TextureFormat,
    ) -> Self {
        let count = w.max(h).max(1).ilog2() + 1;
        let usage = TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_DST
            | TextureUsages::RENDER_ATTACHMENT;
        let tex = texture(device, "plane", (w, h), count, format, usage);
        let levels: Vec<_> = (0..count)
            .map(|l| {
                tex.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: l,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let steps = levels
            .iter()
            .map(|v| {
                let r = vec![
                    wgpu::BindingResource::TextureView(v),
                    wgpu::BindingResource::Sampler(&m.sampler),
                ];
                bind(device, &m.layout, r)
            })
            .collect();
        Self {
            all: tex.create_view(&Default::default()),
            tex,
            levels,
            steps,
        }
    }

    fn halve(&self, enc: &mut wgpu::CommandEncoder, pipe: &wgpu::RenderPipeline, used: u32) {
        for l in 1..(used as usize).min(self.levels.len()) {
            let mut p = pass(enc, "mip", &self.levels[l], false);
            p.set_pipeline(pipe);
            p.set_bind_group(0, &self.steps[l - 1], &[]);
            p.draw(0..3, 0..1);
        }
    }
}

pub struct Planes {
    dims: (u32, u32),
    y: Plane,
    c: Plane,
    lane: Lane,
}

fn rows((w, h): (u32, u32)) -> [Rows; 2] {
    [(w, h, 1), (w / 2 * 2, h / 2, 2)].map(|(bytes, count, px_bytes)| Rows {
        bytes,
        count,
        px_bytes,
    })
}

impl Planes {
    pub fn new(device: &Arc<wgpu::Device>, m: &Mipper, (w, h): (u32, u32)) -> Self {
        Self {
            dims: (w, h),
            lane: Lane::new(device, &rows((w, h))),
            y: Plane::new(device, m, (w, h), R8Unorm),
            c: Plane::new(device, m, ((w / 2).max(1), (h / 2).max(1)), Rg8Unorm),
        }
    }

    pub fn dims(&self) -> (u32, u32) {
        self.dims
    }

    pub fn views(&self) -> [&wgpu::TextureView; 2] {
        [&self.y.all, &self.c.all]
    }

    pub fn load(&mut self, enc: &mut wgpu::CommandEncoder, m: &Mipper, px: &[u8], levels: u32) {
        let (w, h) = self.dims;
        let luma = (w * h) as usize;
        if px.len() < luma * 3 / 2 {
            return;
        }
        let [y, c] = rows(self.dims);
        let planes = [(&self.y.tex, &px[..luma], y), (&self.c.tex, &px[luma..], c)];
        self.lane.send(enc, &planes);
        self.y.halve(enc, &m.y, levels);
        self.c.halve(enc, &m.c, levels);
    }

    pub fn sent(&mut self) {
        self.lane.sent();
    }
}
