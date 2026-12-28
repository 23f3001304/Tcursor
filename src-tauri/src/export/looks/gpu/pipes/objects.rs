use super::build::{build, Spec};
use super::{Pipe, Pipes, Stand, HDR, OWN};
use crate::export::looks::ink::pen::own::Own;
use crate::export::looks::shaders;
use wgpu::{BlendState, TextureFormat};

impl Pipes {
    // A pass of `only.wgsl`.
    pub fn only(&mut self, fs: &'static str, target: TextureFormat) -> Option<Pipe> {
        self.get(format!("{fs} {target:?}"), |p| {
            let source = format!("{}{}", shaders::COMMON, shaders::ONLY);
            Some(p.full(source, fs, target))
        })
    }

    // A shape in space that shows how much of an object is on it instead of its colours.
    pub fn cast(&mut self, name: &str, stand: Stand, own: Option<&Own>) -> Option<Pipe> {
        let (fs, blend) = match stand {
            Stand::Alone => ("fs_cast", None),
            _ => (
                "fs_cast_held",
                Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ),
        };
        let called = own.map_or(name.to_string(), |o| format!("{name}{OWN}{}", o.key));
        let key = format!("{fs} {called}");
        self.forget(&key);
        self.get(key, |p| {
            Some(build(
                &p.device,
                Spec {
                    source: shaders::mesh_source(name, own)?,
                    vs: "vs_mesh",
                    fs,
                    layouts: &[&p.main, &p.pictures],
                    target: HDR,
                    blend,
                    deep: Some(true),
                    quads: false,
                },
            ))
        })
    }
}
