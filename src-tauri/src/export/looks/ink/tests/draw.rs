use crate::export::gpu::device::{align_up, linear_sampler, shared_device, texture};
use crate::export::looks::ink::pen::{Ink, Quad};
use crate::export::looks::shaders::ink_source;
use std::sync::OnceLock;
use wgpu::*;

pub fn source() -> String {
    ink_source(None)
}

fn pipeline(device: &Device) -> &'static RenderPipeline {
    static P: OnceLock<RenderPipeline> = OnceLock::new();
    P.get_or_init(|| {
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("ink"),
            source: ShaderSource::Wgsl(source().into()),
        });
        let attributes: Vec<VertexAttribute> = (0..std::mem::size_of::<Quad>() as u32 / 16)
            .map(|i| VertexAttribute {
                format: VertexFormat::Float32x4,
                offset: 16 * i as u64,
                shader_location: i,
            })
            .collect();
        let over = BlendComponent {
            src_factor: BlendFactor::One,
            dst_factor: BlendFactor::OneMinusSrcAlpha,
            operation: BlendOperation::Add,
        };
        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("ink"),
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: "vs_ink",
                buffers: &[VertexBufferLayout {
                    array_stride: std::mem::size_of::<Quad>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &attributes,
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &module,
                entry_point: "fs_ink",
                targets: &[Some(ColorTargetState {
                    format: TextureFormat::Rgba8Unorm,
                    blend: Some(BlendState {
                        color: over,
                        alpha: over,
                    }),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        })
    })
}

fn filled(device: &Device, queue: &Queue, bytes: &[u8], usage: BufferUsages) -> Buffer {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: None,
        size: align_up(bytes.len().max(16) as u32, 16) as u64,
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buffer, 0, bytes);
    buffer
}

// Draws a sheet of words the way the renderer does. RGBA, the opacity already in the colours.
pub fn pixels(ink: &Ink, (w, h): (u32, u32)) -> Option<Vec<u8>> {
    let (device, queue) = shared_device()?;
    let pipe = pipeline(&device);
    let mut numbers = vec![0f32; 1024];
    (numbers[0], numbers[1]) = (w as f32, h as f32);
    let (uniform, vertex) = (BufferUsages::UNIFORM, BufferUsages::VERTEX);
    let u = filled(&device, &queue, bytemuck::cast_slice(&numbers), uniform);
    let quads = filled(
        &device,
        &queue,
        bytemuck::cast_slice::<Quad, u8>(&ink.quads),
        vertex,
    );
    let size = |width, height| Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let kept = |(w, h): (u32, u32), data: &[u8], bytes: u32, format| {
        let used = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let tex = texture(&device, "atlas", (w, h), 1, format, used);
        let layout = ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(w * bytes),
            rows_per_image: None,
        };
        queue.write_texture(tex.as_image_copy(), data, layout, size(w, h));
        tex
    };
    let seen = |t: Texture| t.create_view(&Default::default());
    let a = &ink.atlas;
    let atlas = seen(kept(a.size, &a.data, 1, TextureFormat::R8Unorm));
    let pictures = seen(match a.pictures.data.is_empty() {
        true => kept((1, 1), &[0; 4], 4, TextureFormat::Rgba8Unorm),
        false => kept(
            a.pictures.size,
            &a.pictures.data,
            4,
            TextureFormat::Rgba8Unorm,
        ),
    });
    // One small layer in place of the recording.
    let film = kept((1, 1), &[0, 0, 0, 255], 4, TextureFormat::Rgba8Unorm);
    let film = film.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..Default::default()
    });
    let used = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
    let sheet = texture(&device, "sheet", (w, h), 1, TextureFormat::Rgba8Unorm, used);
    let samp = linear_sampler(&device);
    let target = sheet.create_view(&Default::default());
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipe.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: u.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(&samp),
            },
            BindGroupEntry {
                binding: 2,
                resource: BindingResource::TextureView(&atlas),
            },
            BindGroupEntry {
                binding: 3,
                resource: BindingResource::TextureView(&film),
            },
            BindGroupEntry {
                binding: 4,
                resource: BindingResource::TextureView(&pictures),
            },
        ],
    });
    let row = align_up(w * 4, COPY_BYTES_PER_ROW_ALIGNMENT);
    let back = device.create_buffer(&BufferDescriptor {
        label: None,
        size: (row * h) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &target,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::TRANSPARENT),
                    store: StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.set_vertex_buffer(0, quads.slice(..));
        pass.draw(0..6, 0..ink.quads.len() as u32);
    }
    let to = ImageCopyBuffer {
        buffer: &back,
        layout: ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: None,
        },
    };
    enc.copy_texture_to_buffer(sheet.as_image_copy(), to, size(w, h));
    queue.submit([enc.finish()]);
    back.slice(..)
        .map_async(MapMode::Read, |r| r.expect("mapped"));
    device.poll(Maintain::Wait);
    let bytes = back.slice(..).get_mapped_range();
    let rows = bytes.chunks_exact(row as usize);
    Some(rows.flat_map(|r| r[..w as usize * 4].to_vec()).collect())
}
