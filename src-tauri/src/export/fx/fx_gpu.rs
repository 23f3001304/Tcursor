use crate::export::fx::fx_gpu_pipeline::{build_pipeline, r8_texture};
use crate::export::fx::fx_state::{FxRenderer, FxState};
use crate::export::fx::fx_uniforms::build_fx_u;
use crate::export::gpu::device::{
    bind, linear_sampler, pass, shared_device, texture, write_rect, FORMAT,
};
use crate::export::gpu::engine::readback::{target, Packer};
use crate::export::gpu::frame::Pixels;
use std::sync::{Arc, Mutex};
use wgpu::util::DeviceExt;

pub struct FxPass {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    sampler: wgpu::Sampler,
    bind_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    mask: Mutex<Option<(u64, wgpu::TextureView)>>,
    blank: wgpu::TextureView,
}

impl FxPass {
    pub fn new(device: &Arc<wgpu::Device>, queue: &Arc<wgpu::Queue>) -> FxPass {
        let (bind_layout, pipeline) = build_pipeline(device);
        FxPass {
            sampler: linear_sampler(device),
            bind_layout,
            pipeline,
            mask: Mutex::new(None),
            blank: r8_texture(device, queue, 1, 1, &[255]),
            device: device.clone(),
            queue: queue.clone(),
        }
    }

    pub fn encode(
        &self,
        enc: &mut wgpu::CommandEncoder,
        on: &wgpu::TextureView,
        to: &wgpu::TextureView,
        (ow, oh): (u32, u32),
        state: &FxState,
    ) {
        let ubuf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("fx"),
                contents: bytemuck::bytes_of(&build_fx_u(state, ow, oh)),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let glass = state.lens.as_ref().and_then(|l| l.glass.as_ref());
        let mut cache = self.mask.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = glass.map(|g| &g.mask) {
            if cache.as_ref().map(|(k, _)| *k) != Some(m.key) {
                let view = r8_texture(&self.device, &self.queue, m.w, m.h, &m.a);
                *cache = Some((m.key, view));
            }
        }
        let mask = match (glass, cache.as_ref()) {
            (Some(_), Some((_, v))) => v,
            _ => &self.blank,
        };
        let r = vec![
            wgpu::BindingResource::TextureView(on),
            wgpu::BindingResource::Sampler(&self.sampler),
            ubuf.as_entire_binding(),
            wgpu::BindingResource::TextureView(mask),
        ];
        let group = bind(&self.device, &self.bind_layout, r);
        let mut p = pass(enc, "fx", to, false);
        p.set_pipeline(&self.pipeline);
        p.set_bind_group(0, &group, &[]);
        p.draw(0..3, 0..1);
    }
}

pub struct GpuFx {
    pass: FxPass,
    frame: wgpu::Texture,
    frame_view: wgpu::TextureView,
    done: wgpu::TextureView,
    packer: Mutex<Packer>,
}

impl GpuFx {
    pub fn new(ow: u32, oh: u32) -> Option<GpuFx> {
        let (device, queue) = shared_device()?;
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let frame = texture(&device, "fx frame", (ow, oh), 1, FORMAT, usage);
        let done = target(&device, (ow, oh));
        Some(GpuFx {
            pass: FxPass::new(&device, &queue),
            frame_view: frame.create_view(&Default::default()),
            frame,
            packer: Mutex::new(Packer::new(&device, &done, (ow, oh), Pixels::Bgra)),
            done,
        })
    }

    fn run(&self, out: &mut [u8], ow: u32, oh: u32, state: &FxState) -> anyhow::Result<()> {
        let FxPass { device, queue, .. } = &self.pass;
        write_rect(queue, &self.frame, out, ow * 4, [0, 0, ow, oh], 4);
        let mut enc = device.create_command_encoder(&Default::default());
        self.pass
            .encode(&mut enc, &self.frame_view, &self.done, (ow, oh), state);
        let sent = {
            let packer = self.packer.lock().unwrap_or_else(|e| e.into_inner());
            packer.submit(device, queue, enc)?
        };
        sent.read(|px| out.copy_from_slice(px))
    }
}

impl FxRenderer for GpuFx {
    fn apply(&self, out: &mut [u8], ow: u32, oh: u32, state: &FxState) {
        if let Err(e) = self.run(out, ow, oh, state) {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| eprintln!("fx: {e}; falling back to the CPU renderer"));
            crate::export::fx::fxdraw::CpuFx.apply(out, ow, oh, state);
        }
    }
}

#[cfg(test)]
#[path = "fx_gpu_tests.rs"]
mod tests;
