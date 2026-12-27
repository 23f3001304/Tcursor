use super::soften::{grain, soften};
use crate::export::types::{Background, Rgb};
use crate::settings::background::{BackgroundKind, BackgroundSettings};
use crate::settings::bg_asset;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

pub fn build(
    settings: &BackgroundSettings,
    mesh_jpg: &[u8],
    w: u32,
    h: u32,
    project_dir: &Path,
) -> Vec<u8> {
    use crate::export::pipeline::ffio;
    let legacy = || {
        ffio::decode_image(mesh_jpg, w, h).unwrap_or_else(|_| render(&Background::default(), w, h))
    };
    let base = || match crate::settings::wallpapers::wallpaper_by_id(&settings.mesh) {
        Some(wp) => ffio::decode_image_cover(wp.bytes, w, h).unwrap_or_else(|_| legacy()),
        None => legacy(),
    };
    let mut buf = match settings.kind {
        BackgroundKind::Mesh => base(),
        BackgroundKind::Image | BackgroundKind::Video => match asset_file(settings, project_dir) {
            Some(f) => ffio::decode_file_cover(&f, w, h).unwrap_or_else(|_| {
                warn_asset(&f.display());
                base()
            }),
            None => {
                warn_asset(&settings.asset.as_deref().unwrap_or("(none)"));
                base()
            }
        },
        BackgroundKind::Solid => render(&Background::Solid(rgb(settings.solid)), w, h),
        BackgroundKind::Gradient => render(
            &Background::Gradient {
                from: rgb(settings.gradient_from),
                mid: settings.gradient_mid.map(rgb),
                to: rgb(settings.gradient_to),
                angle_deg: settings.gradient_angle_deg,
            },
            w,
            h,
        ),
    };
    if settings.blur > 0.0 {
        blur(&mut buf, w, h, settings.blur);
    }
    apply_dim(&mut buf, settings.dim_clamped());
    buf
}

fn asset_file(settings: &BackgroundSettings, project_dir: &Path) -> Option<PathBuf> {
    match settings.kind {
        BackgroundKind::Image | BackgroundKind::Video => {
            bg_asset::asset_path(project_dir, settings.asset.as_deref().unwrap_or(""))
        }
        _ => None,
    }
}

pub fn video_source(settings: &BackgroundSettings, project_dir: &Path) -> Option<PathBuf> {
    (settings.kind == BackgroundKind::Video)
        .then(|| asset_file(settings, project_dir))
        .flatten()
}

pub fn apply_dim(buf: &mut [u8], dim: f32) {
    let k = 1.0 - dim.clamp(-1.0, 1.0);
    if k == 1.0 {
        return;
    }
    for px in buf.chunks_exact_mut(4) {
        for c in px.iter_mut().take(3) {
            *c = (*c as f32 * k).round() as u8;
        }
    }
}

fn warn_asset(what: &dyn std::fmt::Display) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        eprintln!("[BG] background asset unusable ({what}) - falling back to the wallpaper")
    });
}

fn rgb(c: [u8; 3]) -> Rgb {
    Rgb {
        r: c[0],
        g: c[1],
        b: c[2],
    }
}

fn blur(buf: &mut [u8], w: u32, h: u32, amount: f32) {
    let r = amount.clamp(0.0, 1.0) * 0.03 * w.min(h) as f32;
    soften(buf, w as usize, r.round() as usize);
}

pub fn render(bg: &Background, w: u32, h: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (w * h * 4) as usize];
    match bg {
        Background::Solid(c) => fill(&mut buf, w, h, |_, _| *c),
        Background::Image(_) => {
            fill(&mut buf, w, h, |_, _| Rgb {
                r: 24,
                g: 24,
                b: 30,
            });
        }
        Background::Gradient {
            from,
            mid,
            to,
            angle_deg,
        } => {
            let rad = angle_deg.to_radians();
            let (dx, dy) = (rad.cos(), rad.sin());
            let (wf, hf) = (w as f32 - 1.0, h as f32 - 1.0);
            let corners = [0.0, wf * dx, hf * dy, wf * dx + hf * dy];
            let pmin = corners.iter().cloned().fold(f32::INFINITY, f32::min);
            let pmax = corners.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let range = (pmax - pmin).max(1e-6);
            buf.par_chunks_exact_mut(w as usize * 4)
                .enumerate()
                .for_each(|(y, row)| {
                    for (x, px) in row.chunks_exact_mut(4).enumerate() {
                        let t =
                            (((x as f32 * dx) + (y as f32 * dy) - pmin) / range).clamp(0.0, 1.0);
                        let c = match mid {
                            None => lerp(*from, *to, t),
                            Some(m) if t < 0.5 => lerp(*from, *m, t * 2.0),
                            Some(m) => lerp(*m, *to, (t - 0.5) * 2.0),
                        };
                        let lift = grain(x, y);
                        for (out, v) in px.iter_mut().zip([c[2], c[1], c[0], 255.0]) {
                            *out = (v + lift) as u8;
                        }
                    }
                });
        }
    }
    buf
}

fn fill(buf: &mut [u8], w: u32, h: u32, f: impl Fn(u32, u32) -> Rgb) {
    for y in 0..h {
        for x in 0..w {
            let c = f(x, y);
            let i = ((y * w + x) * 4) as usize;
            buf[i] = c.b;
            buf[i + 1] = c.g;
            buf[i + 2] = c.r;
            buf[i + 3] = 255;
        }
    }
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> [f32; 3] {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b)].map(|(x, y)| x as f32 + (y as f32 - x as f32) * t)
}

#[cfg(test)]
#[path = "background_tests.rs"]
mod tests;
