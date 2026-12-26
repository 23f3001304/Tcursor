use crate::export::gpu::device::{bind, buffer_entry, layout, tex_entry, texture};
use crate::export::gpu::frame::Pixels;
use anyhow::{anyhow, Result};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use wgpu::util::DeviceExt;

const RING: usize = 5;
const ROW_WORDS: u32 = 64 * 256;

pub struct Pending {
    device: Arc<wgpu::Device>,
    mapped: Receiver<bool>,
    slot: Option<wgpu::Buffer>,
    back: Sender<wgpu::Buffer>,
    bytes: u64,
}

impl Pending {
    // INVARIANT: never `Maintain::Wait` here. It holds the lock `Queue::submit` needs, so the next
    // frame could not be sent while this one is still being drawn.
    fn arrived(&self) -> bool {
        loop {
            self.device.poll(wgpu::Maintain::Poll);
            match self
                .mapped
                .recv_timeout(std::time::Duration::from_micros(300))
            {
                Ok(ok) => return ok,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return false,
            }
        }
    }

    pub fn read<T>(mut self, f: impl FnOnce(&[u8]) -> T) -> Result<T> {
        let slot = self.slot.take().expect("a frame is read once");
        if !self.arrived() {
            slot.unmap();
            let _ = self.back.send(slot);
            return Err(anyhow!("the graphics card dropped a rendered frame"));
        }
        let out = {
            let view = slot.slice(..self.bytes).get_mapped_range();
            f(&view)
        };
        slot.unmap();
        let _ = self.back.send(slot);
        Ok(out)
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(slot) = self.slot.take() {
            slot.unmap();
            let _ = self.back.send(slot);
        }
    }
}

pub struct Packer {
    want: Pixels,
    bytes: u64,
    groups: (u32, u32),
    pipeline: wgpu::ComputePipeline,
    bind: wgpu::BindGroup,
    packed: wgpu::Buffer,
    free: Receiver<wgpu::Buffer>,
    back: Sender<wgpu::Buffer>,
}

impl Packer {
    pub fn new(
        device: &wgpu::Device,
        pic: &wgpu::TextureView,
        (w, h): (u32, u32),
        want: Pixels,
    ) -> Self {
        let bytes = want.bytes(w, h).next_multiple_of(4) as u64;
        let words = (bytes / 4) as u32;
        let compute = wgpu::ShaderStages::COMPUTE;
        let bl = layout(
            device,
            "pack",
            &[
                tex_entry(0, compute),
                buffer_entry(
                    1,
                    compute,
                    wgpu::BufferBindingType::Storage { read_only: false },
                ),
                buffer_entry(2, compute, wgpu::BufferBindingType::Uniform),
            ],
        );
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pack"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/pack.wgsl").into()),
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pack"),
            bind_group_layouts: &[&bl],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("pack"),
            layout: Some(&pl),
            module: &module,
            entry_point: match want {
                Pixels::Nv12 => "nv12",
                Pixels::Bgra => "bgra",
            },
            compilation_options: Default::default(),
            cache: None,
        });
        let packed = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("packed"),
            size: bytes,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let dims = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("pack dims"),
            contents: bytemuck::bytes_of(&[w, h, words, ROW_WORDS]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind = bind(
            device,
            &bl,
            vec![
                wgpu::BindingResource::TextureView(pic),
                packed.as_entire_binding(),
                dims.as_entire_binding(),
            ],
        );
        let (back, free) = channel();
        for _ in 0..RING {
            let _ = back.send(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("readback"),
                size: bytes,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }));
        }
        Self {
            want,
            bytes,
            groups: (words.min(ROW_WORDS).div_ceil(64), words.div_ceil(ROW_WORDS)),
            pipeline,
            bind,
            packed,
            free,
            back,
        }
    }

    pub fn want(&self) -> Pixels {
        self.want
    }

    // INVARIANT: blocks until a slot comes home, which is what holds rendering back when the encoder
    // is slower. Whoever holds frames must read or drop them on another thread, or before the next.
    pub fn submit(
        &self,
        device: &Arc<wgpu::Device>,
        queue: &wgpu::Queue,
        mut enc: wgpu::CommandEncoder,
    ) -> Result<Pending> {
        let slot = self.free.recv().map_err(|_| anyhow!("no readback slot"))?;
        {
            let mut p = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("pack"),
                timestamp_writes: None,
            });
            p.set_pipeline(&self.pipeline);
            p.set_bind_group(0, &self.bind, &[]);
            p.dispatch_workgroups(self.groups.0, self.groups.1, 1);
        }
        enc.copy_buffer_to_buffer(&self.packed, 0, &slot, 0, self.bytes);
        queue.submit(Some(enc.finish()));
        let (tx, mapped) = channel();
        slot.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r.is_ok());
        });
        Ok(Pending {
            device: device.clone(),
            mapped,
            slot: Some(slot),
            back: self.back.clone(),
            bytes: self.bytes,
        })
    }
}

pub fn target(device: &wgpu::Device, dims: (u32, u32)) -> wgpu::TextureView {
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    texture(device, "frame", dims, 1, super::FORMAT, usage).create_view(&Default::default())
}
