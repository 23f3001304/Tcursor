mod build;

use crate::export::gpu::device::{buffer_entry, layout, tex_entry, FORMAT};
use crate::export::looks::ink::pen::own::Own;
use crate::export::looks::made::GLASS;
use crate::export::looks::shaders;
use build::{build, Spec};
use std::collections::HashMap;
use std::sync::Arc;
use wgpu::{BlendComponent, BlendFactor, BlendOperation, BlendState, TextureFormat};

pub type Pipe = Arc<wgpu::RenderPipeline>;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEEP: TextureFormat = TextureFormat::Depth24Plus;
pub const SHEET: TextureFormat = TextureFormat::Rgba8Unorm;
pub const SAMPLES: u32 = 4;
// What stands before the formulas of one text in the name of its shader.
const OWN: &str = " own ";
const OWN_KEPT: usize = 96;

// Puts one picture in the place of another, see-through parts too, by as much as the pass says.
const SWAP: BlendComponent = BlendComponent {
    src_factor: BlendFactor::Constant,
    dst_factor: BlendFactor::OneMinusConstant,
    operation: BlendOperation::Add,
};

// How a shape in space is drawn: over the picture, with another shape on its window, or as the shape
// that will be on the next one's window and leaves the wallpaper behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stand {
    Alone,
    Holds,
    Inner,
}

// Every shader the looks use, built when it is first needed.
pub struct Pipes {
    device: Arc<wgpu::Device>,
    pub main: wgpu::BindGroupLayout,
    pub pictures: wgpu::BindGroupLayout,
    pub copying: wgpu::BindGroupLayout,
    made: HashMap<String, Pipe>,
}

fn sampler_both(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ..crate::export::gpu::device::sampler_entry(binding)
    }
}

fn array_entry(binding: u32, stage: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    let mut e = tex_entry(binding, stage);
    if let wgpu::BindingType::Texture { view_dimension, .. } = &mut e.ty {
        *view_dimension = wgpu::TextureViewDimension::D2Array;
    }
    e
}

impl Pipes {
    pub fn new(device: &Arc<wgpu::Device>) -> Pipes {
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let frag = wgpu::ShaderStages::FRAGMENT;
        let main = [
            buffer_entry(0, both, wgpu::BufferBindingType::Uniform),
            sampler_both(1),
            tex_entry(2, both),
            array_entry(3, both),
            tex_entry(4, both),
        ];
        let pictures = [0, 1, 2].map(|b| tex_entry(b, both));
        let copying = [tex_entry(0, frag), sampler_both(1)];
        Pipes {
            main: layout(device, "look", &main),
            pictures: layout(device, "look pictures", &pictures),
            copying: layout(device, "look copy", &copying),
            made: HashMap::new(),
            device: device.clone(),
        }
    }

    fn get(&mut self, key: String, spec: impl FnOnce(&Pipes) -> Option<Pipe>) -> Option<Pipe> {
        if let Some(p) = self.made.get(&key) {
            return Some(p.clone());
        }
        let made = spec(self)?;
        self.made.insert(key, made.clone());
        Some(made)
    }

    fn full(&self, source: String, fs: &str, target: TextureFormat) -> Pipe {
        build(
            &self.device,
            Spec {
                source,
                vs: "vs",
                fs,
                layouts: &[&self.main, &self.pictures],
                target,
                blend: None,
                deep: None,
                quads: false,
            },
        )
    }

    // INVARIANT: somebody who writes a formula makes a new shader with every letter they type, so only the
    // last ones of these are kept.
    fn forget(&mut self, key: &str) {
        let own = |k: &String| k.contains(OWN);
        if key.contains(OWN) && !self.made.contains_key(key) {
            if self.made.keys().filter(|k| own(k)).count() >= OWN_KEPT {
                self.made.retain(|k, _| !own(k));
            }
        }
    }

    pub fn fx(&mut self, name: &str, own: Option<&Own>) -> Option<Pipe> {
        let own = own.filter(|o| o.fx.is_some());
        let key = own.map_or(format!("fx {name}"), |o| format!("fx {name}{OWN}{}", o.key));
        self.forget(&key);
        self.get(key, |p| {
            Some(p.full(shaders::fx_source(name, own)?, "fs", HDR))
        })
    }

    pub fn dabs(&mut self, name: &str) -> Option<Pipe> {
        self.get(format!("dabs {name}"), |p| {
            Some(build(
                &p.device,
                Spec {
                    source: shaders::dabs_source(name)?,
                    vs: "vs_dab",
                    fs: "fs_dab",
                    layouts: &[&p.main],
                    target: HDR,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    deep: None,
                    quads: false,
                },
            ))
        })
    }

    // What lies behind the shape, the shape, and how much light it takes.
    pub fn mesh(&mut self, name: &str, stand: Stand, own: Option<&Own>) -> Option<[Pipe; 3]> {
        let laid = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let (under, shape, blend) = match stand {
            Stand::Alone => ("fs_under", "fs_mesh", None),
            Stand::Holds => ("fs_under", "fs_held", laid),
            Stand::Inner => ("fs_inner_under", "fs_inner", laid),
        };
        // Sheets that are seen through lie in their own order, whatever is nearer.
        let glass = name == GLASS && stand == Stand::Alone;
        let (shape, deep, blend) = match glass {
            true => ("fs_glass", Some(false), laid),
            false => (shape, Some(true), blend),
        };
        let called = own.map_or(name.to_string(), |o| format!("{name}{OWN}{}", o.key));
        let parts = [
            ("vs", under, Some(false), None),
            ("vs_mesh", shape, deep, blend),
            ("vs_dark", "fs_dark", None, None),
        ];
        let [a, b, c] = parts.map(|(vs, fs, deep, blend)| {
            let key = format!("{fs} {called}");
            self.forget(&key);
            self.get(key, |p| {
                Some(build(
                    &p.device,
                    Spec {
                        source: shaders::mesh_source(name, own)?,
                        vs,
                        fs,
                        layouts: &[&p.main, &p.pictures],
                        target: HDR,
                        blend,
                        deep,
                        quads: false,
                    },
                ))
            })
        });
        Some([a?, b?, c?])
    }

    pub fn scene(&mut self, fs: &'static str) -> Option<Pipe> {
        self.get(fs.to_string(), |p| {
            Some(p.full(format!("{}{}", shaders::COMMON, shaders::SCENE), fs, HDR))
        })
    }

    pub fn sea(&mut self) -> Option<Pipe> {
        self.get("sea".to_string(), |p| {
            Some(p.full(
                format!("{}{}", shaders::COMMON, shaders::SEA),
                "fs_sea",
                FORMAT,
            ))
        })
    }

    // Laid over the window's own picture, which such a pass must not read.
    pub fn onto(&mut self, fs: &'static str) -> Option<Pipe> {
        let blend = match fs {
            "fs_keep" => BlendState {
                color: SWAP,
                alpha: SWAP,
            },
            _ => BlendState::PREMULTIPLIED_ALPHA_BLENDING,
        };
        self.get(fs.to_string(), |p| {
            Some(build(
                &p.device,
                Spec {
                    source: format!("{}{}", shaders::COMMON, shaders::ONTO),
                    vs: "vs_onto",
                    fs,
                    layouts: &[&p.main, &p.pictures],
                    target: FORMAT,
                    blend: Some(blend),
                    deep: None,
                    quads: false,
                },
            ))
        })
    }

    pub fn ink(&mut self, own: Option<&Own>) -> Option<Pipe> {
        let own = own.filter(|o| o.ink.is_some());
        let key = own.map_or("ink".to_string(), |o| format!("ink{OWN}{}", o.key));
        self.forget(&key);
        self.get(key, |p| {
            Some(build(
                &p.device,
                Spec {
                    source: shaders::ink_source(own),
                    vs: "vs_ink",
                    fs: "fs_ink",
                    layouts: &[&p.main],
                    target: SHEET,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    deep: None,
                    quads: true,
                },
            ))
        })
    }

    pub fn copy(&mut self, fs: &'static str, to: TextureFormat) -> Option<Pipe> {
        let source = if fs == "fs_soft" {
            shaders::DOWN
        } else {
            shaders::COPY
        };
        let entry = if fs == "fs_soft" { "fs" } else { fs };
        self.get(format!("{fs} {to:?}"), |p| {
            Some(build(
                &p.device,
                Spec {
                    source: source.to_string(),
                    vs: "vs",
                    fs: entry,
                    layouts: &[&p.copying],
                    target: to,
                    blend: None,
                    deep: None,
                    quads: false,
                },
            ))
        })
    }
}
