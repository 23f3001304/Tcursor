use super::pipes::SHEET;
use super::rooms::Reg;
use super::Chain;
use crate::export::gpu::device::{bind, pass};
use crate::export::looks::made::time::memory::{Past, KEPT};
use std::sync::Arc;
use wgpu::{BindingResource, CommandEncoder, TextureUsages};
use wgpu::{TextureView, TextureViewDescriptor, TextureViewDimension};

// They are looked at while they pass by, so they are never larger than this. Fourteen of them are 65 MB.
const LONG_EDGE: u32 = 1440;
// More effects than this do not look back at the same time.
const RINGS: usize = 4;
// An effect that was not drawn for so many pictures is over, and its room is given back.
const FORGOTTEN: u64 = 240;

// The last pictures of one effect, each on the layer that its number says, counted round and round.
struct Ring {
    who: u64,
    all: Arc<TextureView>,
    one: Vec<TextureView>,
    held: [Option<usize>; KEPT],
    used: u64,
}

pub struct Pasts {
    device: Arc<wgpu::Device>,
    dims: (u32, u32),
    rings: Vec<Ring>,
    now: u64,
}

fn small((w, h): (u32, u32)) -> (u32, u32) {
    let k = (LONG_EDGE as f32 / w.max(h) as f32).min(1.0);
    let one = |v: u32| ((v as f32 * k).round() as u32).max(1);
    (one(w), one(h))
}

impl Pasts {
    pub fn new(device: &Arc<wgpu::Device>, dims: (u32, u32)) -> Pasts {
        Pasts {
            device: device.clone(),
            dims: small(dims),
            rings: Vec::new(),
            now: 0,
        }
    }

    pub fn next(&mut self) {
        self.now += 1;
        let now = self.now;
        self.rings.retain(|r| now - r.used < FORGOTTEN);
    }

    pub fn forget(&mut self) {
        self.rings.clear();
    }

    // How much larger the picture is than the ones that are kept.
    pub fn shrink(&self, out: (u32, u32)) -> f32 {
        out.0 as f32 / self.dims.0 as f32
    }

    pub fn of(&self, p: &Past) -> Option<Arc<TextureView>> {
        let ring = self.rings.iter().find(|r| r.who == p.who);
        ring.map(|r| r.all.clone())
    }

    // The layers the picture of this moment has to go to. Usually one, and only now and then. It also takes the
    // place of older ones that were never drawn, because the player was late or the effect has just begun.
    pub fn wanted(&mut self, p: &Past) -> Vec<&TextureView> {
        if !self.rings.iter().any(|r| r.who == p.who) {
            if self.rings.len() >= RINGS {
                let oldest = (0..RINGS).min_by_key(|i| self.rings[*i].used);
                self.rings.remove(oldest.unwrap_or(0));
            }
            self.rings.push(ring(&self.device, self.dims, p.who));
        }
        let at = self.rings.iter().position(|r| r.who == p.who);
        let ring = &mut self.rings[at.expect("just added")];
        ring.used = self.now;
        // One place stays free: the oldest picture may still be mixed with the one after it.
        let from = (p.newest + 2).saturating_sub(KEPT);
        let late: Vec<usize> = (from..=p.newest)
            .filter(|n| ring.held[n % KEPT] != Some(*n))
            .collect();
        for n in &late {
            ring.held[n % KEPT] = Some(*n);
        }
        late.iter().map(|n| &ring.one[n % KEPT]).collect()
    }
}

impl Chain {
    // A picture that was only drawn to be remembered.
    pub fn give(&mut self, r: Reg) {
        self.rooms.give(r);
    }

    // What an effect remembers belongs to the run of pictures it was made in.
    pub fn forget_pasts(&mut self) {
        self.pasts.forget();
    }

    pub(super) fn remember(&mut self, enc: &mut CommandEncoder, p: &Past, last: &Reg) {
        let level = self.pasts.shrink(self.dims).max(1.0).log2().floor() as usize;
        let from = &last.one[level.min(last.one.len() - 1)];
        let Some(pipe) = self.pipes.copy("fs_fit", SHEET) else {
            return;
        };
        let r = vec![
            BindingResource::TextureView(from),
            BindingResource::Sampler(&self.sampler),
        ];
        let g = bind(&self.device, &self.pipes.copying, r);
        for to in self.pasts.wanted(p) {
            let mut p = pass(enc, "look past", to, false);
            p.set_pipeline(&pipe);
            p.set_bind_group(0, &g, &[]);
            p.draw(0..3, 0..1);
        }
    }
}

fn ring(device: &wgpu::Device, (width, height): (u32, u32), who: u64) -> Ring {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("look past"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: KEPT as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SHEET,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let one = |layer: u32| {
        tex.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..Default::default()
        })
    };
    Ring {
        who,
        all: Arc::new(tex.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..Default::default()
        })),
        one: (0..KEPT as u32).map(one).collect(),
        held: [None; KEPT],
        used: 0,
    }
}
