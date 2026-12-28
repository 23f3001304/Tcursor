use super::build::{build, Spec};
use super::{Pipe, Pipes, HDR};
use crate::export::looks::shaders;
use wgpu::{BlendState, TextureFormat};

impl Pipes {
    // Adds a picture to another one, as much of it as the blend constant says.
    pub fn add(&mut self) -> Option<Pipe> {
        let part = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Constant,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        self.get("add".into(), |p| {
            Some(build(
                &p.device,
                Spec {
                    source: shaders::COPY.to_string(),
                    vs: "vs",
                    fs: "fs",
                    layouts: &[&p.copying],
                    target: HDR,
                    blend: Some(BlendState {
                        color: part,
                        alpha: part,
                    }),
                    deep: None,
                    quads: false,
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
