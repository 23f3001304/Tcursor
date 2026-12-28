use super::pipes::{Pipes, DEEP, HDR, SAMPLES};
use crate::export::gpu::device::{bind, pass, texture, FORMAT};
use crate::export::types::RectF;
use std::sync::Arc;
use wgpu::{BindingResource, TextureUsages, TextureView};

// A picture with its smaller copies.
pub struct Reg {
    pub all: TextureView,
    pub one: Vec<TextureView>,
    pub dims: (u32, u32),
    pub tex: wgpu::Texture,
    downs: Vec<wgpu::BindGroup>,
    format: wgpu::TextureFormat,
}

impl Reg {
    pub fn new(
        device: &wgpu::Device,
        p: &Pipes,
        s: &wgpu::Sampler,
        (w, h): (u32, u32),
        format: wgpu::TextureFormat,
    ) -> Reg {
        let levels = (w.min(h).max(2).ilog2()).clamp(1, 8);
        let usage = TextureUsages::TEXTURE_BINDING
            | TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::COPY_DST;
        let tex = texture(device, "look", (w, h), levels, format, usage);
        let one: Vec<_> = (0..levels).map(|l| level(&tex, 0, l)).collect();
        let downs = one[..one.len() - 1].iter().map(|v| {
            let r = vec![BindingResource::TextureView(v), BindingResource::Sampler(s)];
            bind(device, &p.copying, r)
        });
        Reg {
            dims: (w, h),
            downs: downs.collect(),
            all: tex.create_view(&Default::default()),
            one,
            tex,
            format,
        }
    }

    pub fn shrink(&self, enc: &mut wgpu::CommandEncoder, p: &mut Pipes) {
        let Some(soft) = p.copy("fs_soft", self.format) else {
            return;
        };
        for (i, g) in self.downs.iter().enumerate() {
            let mut r = pass(enc, "look small", &self.one[i + 1], false);
            r.set_pipeline(&soft);
            r.set_bind_group(0, g, &[]);
            r.draw(0..3, 0..1);
        }
    }
}

fn level(tex: &wgpu::Texture, layer: u32, l: u32) -> TextureView {
    tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level: l,
        mip_level_count: Some(1),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

// Which moment a layer holds, which version of it, and the part of the recording it shows.
pub type StillKey = ((u32, u64), RectF);

// The recorded window as pictures of its own: how it is now, then the stills the user chose.
pub struct Window {
    pub dims: (u32, u32),
    pub all: TextureView,
    pub stills: Vec<StillKey>,
    layers: Vec<Vec<TextureView>>,
}

impl Window {
    pub fn new(device: &wgpu::Device, (w, h): (u32, u32), layers: u32) -> Window {
        let levels = w.max(h).max(1).ilog2() + 1;
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("look window"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: layers,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        Window {
            dims: (w, h),
            all: tex.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            stills: Vec::new(),
            layers: (0..layers)
                .map(|z| (0..levels).map(|l| level(&tex, z, l)).collect())
                .collect(),
        }
    }

    pub fn layers(&self) -> usize {
        self.layers.len()
    }

    pub fn top(&self, layer: usize) -> &TextureView {
        &self.layers[layer][0]
    }

    pub fn shrink(
        &self,
        device: &wgpu::Device,
        enc: &mut wgpu::CommandEncoder,
        p: &mut Pipes,
        s: &wgpu::Sampler,
        layer: usize,
    ) {
        let Some(half) = p.copy("fs_half", FORMAT) else {
            return;
        };
        for two in self.layers[layer].windows(2) {
            let r = vec![
                BindingResource::TextureView(&two[0]),
                BindingResource::Sampler(s),
            ];
            let g = bind(device, &p.copying, r);
            let mut r = pass(enc, "look window small", &two[1], false);
            r.set_pipeline(&half);
            r.set_bind_group(0, &g, &[]);
            r.draw(0..3, 0..1);
        }
    }
}

// The pictures the passes hand on to each other. They are kept and used again.
pub struct Rooms {
    device: Arc<wgpu::Device>,
    dims: (u32, u32),
    free: Vec<Reg>,
    dark: Option<Reg>,
    space: Option<[TextureView; 2]>,
}

impl Rooms {
    pub fn new(device: &Arc<wgpu::Device>, dims: (u32, u32)) -> Rooms {
        Rooms {
            device: device.clone(),
            dims,
            free: Vec::new(),
            dark: None,
            space: None,
        }
    }

    pub fn take(&mut self, p: &Pipes, s: &wgpu::Sampler) -> Reg {
        let made = self.free.pop();
        made.unwrap_or_else(|| Reg::new(&self.device, p, s, self.dims, HDR))
    }

    pub fn give(&mut self, r: Reg) {
        self.free.push(r);
    }

    // The shadow map, and the two pictures shapes are drawn in: colour and depth, four samples each.
    pub fn space(&mut self, p: &Pipes, s: &wgpu::Sampler) -> (&Reg, &[TextureView; 2]) {
        let (w, h) = self.dims;
        let device = &self.device;
        let dark = self
            .dark
            .get_or_insert_with(|| Reg::new(device, p, s, ((w / 4).max(2), (h / 4).max(2)), HDR));
        let space = self.space.get_or_insert_with(|| {
            [HDR, DEEP].map(|format| {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("look space"),
                    size: wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: SAMPLES,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                });
                tex.create_view(&Default::default())
            })
        });
        (dark, space)
    }
}
