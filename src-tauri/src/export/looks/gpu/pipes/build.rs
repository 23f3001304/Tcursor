use super::{Pipe, DEEP, SAMPLES};
use crate::export::looks::ink::pen::Quad;
use std::sync::Arc;
use wgpu::{BlendState, TextureFormat};

// Everything one pipeline differs in from the others.
pub struct Spec<'a> {
    pub source: String,
    pub vs: &'a str,
    pub fs: &'a str,
    pub layouts: &'a [&'a wgpu::BindGroupLayout],
    pub target: TextureFormat,
    pub blend: Option<BlendState>,
    // Drawn in space: with a depth buffer that this pass writes or only passes by.
    pub deep: Option<bool>,
    pub quads: bool,
}

pub fn build(device: &wgpu::Device, s: Spec) -> Pipe {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(s.fs),
        source: wgpu::ShaderSource::Wgsl(s.source.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(s.fs),
        bind_group_layouts: s.layouts,
        push_constant_ranges: &[],
    });
    let at: [wgpu::VertexAttribute; 13] = std::array::from_fn(|i| wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x4,
        offset: i as u64 * 16,
        shader_location: i as u32,
    });
    let quads = [wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Quad>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &at,
    }];
    Arc::new(
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(s.fs),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: s.vs,
                buffers: if s.quads { &quads } else { &[] },
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: s.fs,
                targets: &[Some(wgpu::ColorTargetState {
                    format: s.target,
                    blend: s.blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: s.deep.map(|write| wgpu::DepthStencilState {
                format: DEEP,
                depth_write_enabled: write,
                depth_compare: match write {
                    true => wgpu::CompareFunction::Less,
                    false => wgpu::CompareFunction::Always,
                },
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: if s.deep.is_some() { SAMPLES } else { 1 },
                mask: !0,
                alpha_to_coverage_enabled: s.deep == Some(true) && s.blend.is_none(),
            },
            multiview: None,
            cache: None,
        }),
    )
}
