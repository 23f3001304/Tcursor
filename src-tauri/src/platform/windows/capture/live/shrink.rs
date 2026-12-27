use anyhow::anyhow;
use wgc_windows::Win32::Graphics::Direct3D11::*;
use wgc_windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};

use super::board::Easel;
use crate::ports::capture::TargetPicture;

// Halvings that leave a picture at least `max_w` wide.
pub(super) fn halvings(w: u32, max_w: u32) -> u32 {
    (0..16).take_while(|n| w >> (n + 1) >= max_w).count() as u32
}

struct Sheets {
    size: (u32, u32),
    level: u32,
    small: (u32, u32),
    whole: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    out: ID3D11Texture2D,
}

// Makes a frame small on the graphics card, so that only the small picture has to be read back.
pub(super) struct Shrink {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    max_w: u32,
    sheets: Option<Sheets>,
}

fn texture(
    device: &ID3D11Device,
    (w, h): (u32, u32),
    like: D3D11_TEXTURE2D_DESC,
) -> anyhow::Result<ID3D11Texture2D> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w,
        Height: h,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        ..like
    };
    let mut made = None;
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut made))? };
    made.ok_or_else(|| anyhow!("CreateTexture2D returned no texture"))
}

impl Sheets {
    fn new(device: &ID3D11Device, size: (u32, u32), max_w: u32) -> anyhow::Result<Self> {
        let level = halvings(size.0, max_w);
        let small = ((size.0 >> level).max(1), (size.1 >> level).max(1));
        let drawn = D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0;
        let whole = texture(
            device,
            size,
            D3D11_TEXTURE2D_DESC {
                MipLevels: level + 1,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: drawn as u32,
                MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32,
                ..Default::default()
            },
        )?;
        let out = texture(
            device,
            small,
            D3D11_TEXTURE2D_DESC {
                MipLevels: 1,
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            },
        )?;
        let mut view = None;
        unsafe { device.CreateShaderResourceView(&whole, None, Some(&mut view))? };
        Ok(Self {
            size,
            level,
            small,
            whole,
            view: view.ok_or_else(|| anyhow!("no view of the texture"))?,
            out,
        })
    }
}

impl Shrink {
    pub fn new(device: ID3D11Device, context: ID3D11DeviceContext, max_w: u32) -> Self {
        Self {
            device,
            context,
            max_w,
            sheets: None,
        }
    }

    pub fn take(&mut self, frame: &ID3D11Texture2D, size: (u32, u32)) -> anyhow::Result<()> {
        if self.sheets.as_ref().is_none_or(|s| s.size != size) {
            self.sheets = Some(Sheets::new(&self.device, size, self.max_w)?);
        }
        if let Some(s) = &self.sheets {
            unsafe {
                self.context
                    .CopySubresourceRegion(&s.whole, 0, 0, 0, 0, frame, 0, None)
            };
        }
        Ok(())
    }
}

impl Easel for Shrink {
    fn read(&mut self) -> Option<TargetPicture> {
        let s = self.sheets.as_ref()?;
        let (w, h) = s.small;
        let row = w as usize * 4;
        let mut bgra = Vec::with_capacity(row * h as usize);
        unsafe {
            self.context.GenerateMips(&s.view);
            self.context
                .CopySubresourceRegion(&s.out, 0, 0, 0, 0, &s.whole, s.level, None);
            let mut there = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&s.out, 0, D3D11_MAP_READ, 0, Some(&mut there))
                .ok()?;
            for y in 0..h as usize {
                let from = (there.pData as *const u8).add(y * there.RowPitch as usize);
                bgra.extend_from_slice(std::slice::from_raw_parts(from, row));
            }
            self.context.Unmap(&s.out, 0);
        }
        Some(TargetPicture { bgra, w, h })
    }
}
