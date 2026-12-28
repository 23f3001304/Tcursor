use wgpu::util::{DeviceExt, TextureDataOrder};
use wgpu::{TextureUsages, TextureView};

// Thresholds without a pattern: 128 by 128, every value equally often, near ones far apart.
const BLUE: &[u8] = include_bytes!("blue.bin");
const BLUE_SIDE: u32 = 128;

pub fn blue(device: &wgpu::Device, queue: &wgpu::Queue) -> TextureView {
    let size = wgpu::Extent3d {
        width: BLUE_SIDE,
        height: BLUE_SIDE,
        depth_or_array_layers: 1,
    };
    let desc = wgpu::TextureDescriptor {
        label: Some("look blue noise"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    };
    let tex = device.create_texture_with_data(queue, &desc, TextureDataOrder::LayerMajor, BLUE);
    tex.create_view(&Default::default())
}
