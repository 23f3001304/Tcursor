use crate::export::gpu::device::align_up;
use rayon::prelude::*;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

const MOST: usize = 6;
const AT_ONCE: usize = 1 << 20;

pub struct Rows {
    pub bytes: u32,
    pub count: u32,
    pub px_bytes: u32,
}

// A few buffers the card reads from, written over and over. A fresh one for every picture (what
// `Queue::write_texture` does) costs more than the copy itself.
pub struct Lane {
    device: Arc<wgpu::Device>,
    free: Receiver<Arc<wgpu::Buffer>>,
    back: Sender<Arc<wgpu::Buffer>>,
    made: usize,
    size: u64,
    used: Option<Arc<wgpu::Buffer>>,
}

impl Lane {
    pub fn new(device: &Arc<wgpu::Device>, planes: &[Rows]) -> Self {
        let (back, free) = channel();
        let size = planes.iter().map(|r| r.stride() * r.count as u64).sum();
        Self {
            device: device.clone(),
            free,
            back,
            made: 0,
            size,
            used: None,
        }
    }

    fn take(&mut self) -> Arc<wgpu::Buffer> {
        if let Ok(b) = self.free.try_recv() {
            return b;
        }
        // INVARIANT: poll, never `Maintain::Wait`, which would hold up the thread that reads the
        // finished pictures. Two seconds without a buffer means the card has lost one.
        for _ in 0..if self.made >= MOST { 10_000 } else { 0 } {
            self.device.poll(wgpu::Maintain::Poll);
            if let Ok(b) = self.free.recv_timeout(Duration::from_micros(200)) {
                return b;
            }
        }
        self.made += 1;
        Arc::new(self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lane"),
            size: self.size,
            usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: true,
        }))
    }

    pub fn send(
        &mut self,
        enc: &mut wgpu::CommandEncoder,
        planes: &[(&wgpu::Texture, &[u8], Rows)],
    ) {
        let slot = self.take();
        {
            let mut view = slot.slice(..).get_mapped_range_mut();
            let mut at = 0usize;
            for (_, px, r) in planes {
                let (tight, wide) = (r.bytes as usize, r.stride() as usize);
                let end = at + wide * r.count as usize;
                let lines = (AT_ONCE / wide).max(1);
                view[at..end]
                    .par_chunks_mut(wide * lines)
                    .zip(px.par_chunks(tight * lines))
                    .for_each(|(to, from)| copy(to, wide, from, tight));
                at = end;
            }
        }
        slot.unmap();
        let mut offset = 0;
        for (tex, _, r) in planes {
            enc.copy_buffer_to_texture(
                wgpu::ImageCopyBuffer {
                    buffer: &slot,
                    layout: wgpu::ImageDataLayout {
                        offset,
                        bytes_per_row: Some(r.stride() as u32),
                        rows_per_image: None,
                    },
                },
                tex.as_image_copy(),
                wgpu::Extent3d {
                    width: r.bytes / r.px_bytes,
                    height: r.count,
                    depth_or_array_layers: 1,
                },
            );
            offset += r.stride() * r.count as u64;
        }
        self.used = Some(slot);
    }

    // INVARIANT: call once the encoder given to `send` is submitted. Mapping before that fails the
    // submission; never calling it leaks the slot.
    pub fn sent(&mut self) {
        let Some(slot) = self.used.take() else {
            return;
        };
        let (back, home) = (self.back.clone(), slot.clone());
        slot.slice(..).map_async(wgpu::MapMode::Write, move |r| {
            if r.is_ok() {
                let _ = back.send(home);
            }
        });
    }
}

fn copy(to: &mut [u8], wide: usize, from: &[u8], tight: usize) {
    if wide == tight {
        return to.copy_from_slice(from);
    }
    for (to, from) in to.chunks_mut(wide).zip(from.chunks_exact(tight)) {
        to[..tight].copy_from_slice(from);
    }
}

impl Rows {
    fn stride(&self) -> u64 {
        align_up(self.bytes, wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) as u64
    }
}
