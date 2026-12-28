use super::look::{asset, dir};
use super::{Kind, CLEAR, FRAMES, FULL, PICTURE};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use zune_core::{colorspace::ColorSpace, options::DecoderOptions};

// RGBA with the opacity in the colours.
#[derive(Debug, PartialEq)]
pub struct Image {
    pub size: [usize; 2],
    pub data: Vec<u8>,
}

type Key = (String, u32, bool);

// Pictures in use, the last used at the end.
#[derive(Default)]
struct Kept {
    all: Vec<(Key, Arc<Image>)>,
    bytes: usize,
}

const MOST: usize = 256 << 20;
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn jpeg(file: &Path) -> Option<zune_jpeg::JpegDecoder<Cursor<Vec<u8>>>> {
    let how = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let bytes = Cursor::new(std::fs::read(file).ok()?);
    Some(zune_jpeg::JpegDecoder::new_with_options(bytes, how))
}

fn is_full(file: &Path) -> bool {
    file.extension().is_some_and(|e| e == FULL)
}

// How large it is, without reading all of it.
pub(super) fn size(file: &Path) -> Option<[usize; 2]> {
    if is_full(file) {
        let mut d = jpeg(file)?;
        d.decode_headers().ok()?;
        let (w, h) = d.dimensions()?;
        return Some([w, h]);
    }
    let mut head = [0u8; 32];
    std::io::Read::read_exact(&mut std::fs::File::open(file).ok()?, &mut head).ok()?;
    let (w, h) = crate::export::pipeline::ffio::png_dims(&head)?;
    Some([w as usize, h as usize])
}

pub(super) fn read(file: &Path) -> Option<Image> {
    if is_full(file) {
        let mut d = jpeg(file)?;
        let data = d.decode().ok()?;
        let (w, h) = d.dimensions()?;
        return Some(Image { size: [w, h], data });
    }
    let mut decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(file).ok()?));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).ok()?;
    data.truncate(info.buffer_size());
    let of = |a: u8, rgb: [u8; 3]| {
        let k = |v: u8| ((v as u32 * a as u32 + 127) / 255) as u8;
        [k(rgb[0]), k(rgb[1]), k(rgb[2]), a]
    };
    let data = match info.color_type {
        png::ColorType::Rgba => data
            .chunks_exact(4)
            .flat_map(|p| of(p[3], [p[0], p[1], p[2]]))
            .collect(),
        png::ColorType::Rgb => data
            .chunks_exact(3)
            .flat_map(|p| of(255, [p[0], p[1], p[2]]))
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .chunks_exact(2)
            .flat_map(|p| of(p[1], [p[0]; 3]))
            .collect(),
        _ => data.iter().flat_map(|v| of(255, [*v; 3])).collect(),
    };
    Some(Image {
        size: [info.width as usize, info.height as usize],
        data,
    })
}

fn kept(key: Key, make: impl FnOnce() -> Option<Image>) -> Option<Arc<Image>> {
    let all = || KEPT.lock().unwrap_or_else(|e| e.into_inner());
    {
        let mut lock = all();
        let k = lock.get_or_insert_default();
        if let Some(i) = k.all.iter().position(|(own, _)| *own == key) {
            let one = k.all.remove(i);
            let image = one.1.clone();
            k.all.push(one);
            return Some(image);
        }
    }
    let image = Arc::new(make()?);
    let mut lock = all();
    let k = lock.get_or_insert_default();
    k.bytes += image.data.len();
    k.all.push((key, image.clone()));
    while k.bytes > MOST && k.all.len() > 1 {
        k.bytes -= k.all.remove(0).1.data.len();
    }
    Some(image)
}

fn frame(dir: &Path, nth: u32) -> PathBuf {
    let one = |kept: &str| dir.join(FRAMES).join(format!("{:04}.{kept}", nth + 1));
    Some(one(FULL))
        .filter(|f| f.is_file())
        .unwrap_or(one(CLEAR))
}

// A picture, or the one of a moving picture that is shown `at` seconds after it began. It begins again at its end.
pub fn image(id: &str, at: f32) -> Option<(u32, Arc<Image>)> {
    let a = asset(id)?;
    let nth = match a.kind {
        Kind::Moving => (at.max(0.0) * a.fps + 1e-3) as u32 % a.frames.max(1),
        // For a model this is its portrait.
        Kind::Picture | Kind::Model => 0,
        Kind::Drawing => return None,
    };
    let own = kept((id.to_string(), nth, false), || {
        let dir = dir(id)?;
        read(&match a.kind {
            Kind::Moving => frame(&dir, nth),
            _ => dir.join(PICTURE),
        })
    });
    Some((nth, own?))
}

const SMALL: usize = 160;
// How far a shadow reaches beyond its picture, in parts of its longer side.
pub const BEYOND: f32 = 0.2;

fn soften(line: &mut [f32], by: usize) {
    for _ in 0..3 {
        let was = line.to_vec();
        let mut sum: f32 = was[..by.min(was.len())].iter().sum();
        for i in 0..was.len() {
            sum += was.get(i + by).copied().unwrap_or(0.0);
            line[i] = sum / (2 * by + 1) as f32;
            sum -= if i >= by { was[i - by] } else { 0.0 };
        }
    }
}

fn dark(of: &Image) -> Image {
    let [w, h] = of.size;
    let k = SMALL as f32 / w.max(h).max(1) as f32;
    let room = (SMALL as f32 * BEYOND) as usize;
    let [sw, sh] = [w, h].map(|v| (v as f32 * k).round().max(1.0) as usize);
    let (tw, th) = (sw + 2 * room, sh + 2 * room);
    let mut a = vec![0.0f32; tw * th];
    for y in 0..sh {
        for x in 0..sw {
            let at =
                |v: usize, s: usize, n: usize| ((v as f32 + 0.5) / s as f32 * n as f32) as usize;
            let (px, py) = (at(x, sw, w).min(w - 1), at(y, sh, h).min(h - 1));
            a[(y + room) * tw + x + room] = of.data[(py * w + px) * 4 + 3] as f32 / 255.0;
        }
    }
    a.chunks_exact_mut(tw).for_each(|row| soften(row, room / 4));
    for x in 0..tw {
        let mut line: Vec<f32> = (0..th).map(|y| a[y * tw + x]).collect();
        soften(&mut line, room / 4);
        line.iter()
            .enumerate()
            .for_each(|(y, v)| a[y * tw + x] = *v);
    }
    let tone = |v: &f32| {
        let v = v.clamp(0.0, 1.0);
        [
            (5.0 * v) as u8,
            (10.0 * v) as u8,
            (23.0 * v) as u8,
            (255.0 * v) as u8,
        ]
    };
    Image {
        size: [tw, th],
        data: a.iter().flat_map(tone).collect(),
    }
}

// The soft shadow of a picture, whatever its outline is.
pub fn shadow(id: &str, nth: u32, of: &Image) -> Option<Arc<Image>> {
    let some = of.size.iter().all(|v| *v > 0);
    kept((id.to_string(), nth, true), || some.then(|| dark(of)))
}
