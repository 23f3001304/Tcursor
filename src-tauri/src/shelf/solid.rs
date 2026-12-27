use super::add::SOLID;
use super::look::{asset, dir};
use super::{Image, Kind, MODEL};
use crate::export::looks::solid::model::{read, Model};
use crate::export::looks::solid::{self, Eye, Ground, Picture, Place, Scene};
use crate::process::proc::ffcmd;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};

// A model that was read, how it becomes one unit high around its middle, and how wide and high it is then.
#[derive(Debug)]
pub struct Figure {
    pub model: Model,
    pub fitted: Place,
    pub size: [f32; 2],
}

// A picture inside of a model that is no PNG.
fn decoded(bytes: &[u8]) -> Option<Picture> {
    let mut c = ffcmd("ffmpeg");
    c.args(["-v", "error", "-i", "pipe:0", "-frames:v", "1"]);
    c.args([
        "-vf",
        "scale='min(2048,iw)':'min(2048,ih)':force_original_aspect_ratio=decrease",
    ]);
    c.args([
        "-pix_fmt",
        "rgba",
        "-c:v",
        "png",
        "-f",
        "image2pipe",
        "pipe:1",
    ]);
    c.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = c.spawn().ok()?;
    let (mut to, own) = (child.stdin.take()?, bytes.to_vec());
    let fed = std::thread::spawn(move || drop(to.write_all(&own)));
    let out = child.wait_with_output().ok()?;
    let _ = fed.join();
    let mut d = png::Decoder::new(out.stdout.as_slice());
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let mut data = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut data).ok()?;
    data.truncate(info.buffer_size());
    (info.color_type == png::ColorType::Rgba)
        .then(|| Picture::new([info.width, info.height], data))?
}

pub fn figure(
    bytes: &[u8],
    name: &str,
    more: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<Figure, String> {
    let model = read(bytes, name, more, &decoded)?;
    let fitted = model.fitted();
    let start = [[f32::MAX; 2], [f32::MIN; 2]];
    let things = model.things(None, 0.0, &|_| None);
    let [lo, hi] = things.iter().fold(start, |[lo, hi], t| {
        let mut t = t.clone();
        t.place = fitted.after(&t.place);
        let [a, b] = t.room();
        [
            [lo[0].min(a[0]), lo[1].min(a[1])],
            [hi[0].max(b[0]), hi[1].max(b[1])],
        ]
    });
    let size = [0, 1].map(|i| (hi[i] - lo[i]).max(1e-3));
    Ok(Figure {
        model,
        fitted,
        size,
    })
}

// The model from the front and a little from the side, as people are shown on their pictures.
pub fn portrait(f: &Figure, side: usize) -> Image {
    let clip = (!f.model.clips.is_empty()).then_some(0);
    let mut things = f.model.things(clip, 0.0, &|_| None);
    things
        .iter_mut()
        .for_each(|t| t.place = f.fitted.after(&t.place));
    let scene = Scene {
        things,
        eye: Eye {
            turn: -24.0,
            tip: 10.0,
            zoom: 0.8 / f.size[0].max(1.0),
            ..Eye::default()
        },
        ground: Some(Ground {
            high: -f.size[1] / 2.0,
            ..Ground::default()
        }),
        ..Scene::default()
    };
    Image {
        size: [side, side],
        data: solid::picture(&scene, side, side),
    }
}

const MOST: usize = 8;
type Known = Vec<(String, Option<Arc<Figure>>)>;
static KNOWN: Mutex<Known> = Mutex::new(Vec::new());

fn opened(id: &str) -> Option<Figure> {
    asset(id).filter(|a| a.kind == Kind::Model)?;
    let dir = dir(id)?.join(MODEL);
    let all = std::fs::read_dir(&dir).ok()?.flatten();
    // What lies beside it may have the same name, as in model.obj and model.mtl.
    let main = all.map(|f| f.path()).find(|f| {
        let ext = f.extension().map(|e| e.to_string_lossy().to_lowercase());
        f.file_stem().is_some_and(|n| n == MODEL)
            && ext.is_some_and(|e| SOLID.contains(&e.as_str()))
    })?;
    let bytes = std::fs::read(&main).ok()?;
    let name = main.file_name()?.to_string_lossy().into_owned();
    let more = |name: &str| std::fs::read(dir.join(name)).ok();
    match figure(&bytes, &name, &more) {
        Ok(f) => Some(f),
        Err(e) => {
            eprintln!("[SHELF] {id}: {e}");
            None
        }
    }
}

// A model from the shelf, read once and kept while it is in use.
pub fn model(id: &str) -> Option<Arc<Figure>> {
    let mut all = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = all.iter().position(|(own, _)| own == id) {
        let one = all.remove(i);
        let found = one.1.clone();
        all.push(one);
        return found;
    }
    let found = opened(id).map(Arc::new);
    all.push((id.to_string(), found.clone()));
    if all.len() > MOST {
        all.remove(0);
    }
    found
}

pub(super) fn forget(id: &str) {
    let mut all = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|(own, _)| own != id);
}

// Straight colours for a file: a PNG does not keep the opacity in them.
pub(super) fn save(of: &Image, to: &Path) -> Result<(), String> {
    let plain = |c: &[u8]| {
        let a = c[3].max(1) as u32;
        let own = |v: u8| ((v as u32 * 255 + a / 2) / a).min(255) as u8;
        [own(c[0]), own(c[1]), own(c[2]), c[3]]
    };
    let data: Vec<u8> = of.data.chunks_exact(4).flat_map(plain).collect();
    let file = std::fs::File::create(to).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(
        std::io::BufWriter::new(file),
        of.size[0] as u32,
        of.size[1] as u32,
    );
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(&data).map_err(|e| e.to_string())
}
