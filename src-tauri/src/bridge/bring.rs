use crate::process::proc::ffcmd;
use crate::shelf::add::{add, MOVING, SOLID, STILL};
use std::path::{Path, PathBuf};

// The most things one run brings to the shelf.
const MOST: usize = 8;

fn ending(p: &Path) -> String {
    let e = p.extension().map(|e| e.to_string_lossy().to_lowercase());
    e.unwrap_or_default()
}

fn inside(dir: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut all: Vec<PathBuf> = all.map(|f| f.path()).collect();
    all.sort();
    all
}

// Whether a PNG has an alpha channel, which stands in the 26th byte of the file.
fn see_through(png: &Path) -> bool {
    let read = |mut f: std::fs::File| {
        let mut head = [0u8; 26];
        std::io::Read::read_exact(&mut f, &mut head).map(|()| head[25])
    };
    !matches!(std::fs::File::open(png).and_then(read), Ok(0 | 2))
}

// A folder of pictures becomes a film that keeps what is see-through.
fn film(dir: &Path) -> Result<Option<PathBuf>, String> {
    let all: Vec<PathBuf> = inside(dir)
        .into_iter()
        .filter(|p| ending(p) == "png")
        .collect();
    if all.is_empty() {
        return Ok(None);
    }
    let to = dir.with_extension("mov");
    // Whatever numbers the pictures have, they are counted anew.
    let row = dir.with_extension("row");
    std::fs::create_dir_all(&row).map_err(|e| e.to_string())?;
    for (i, p) in all.iter().enumerate() {
        std::fs::rename(p, row.join(format!("{i}.png"))).map_err(|e| e.to_string())?;
    }
    // Without holes the pictures of a film may be large, and a film of whole pictures would weigh too much.
    let clear = see_through(&row.join("0.png"));
    let how: &[&str] = match clear {
        true => &["-c:v", "png", "-pix_fmt", "rgba"],
        false => &["-c:v", "mjpeg", "-q:v", "2", "-pix_fmt", "yuvj420p"],
    };
    let done = ffcmd("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-framerate",
            "30",
            "-start_number",
            "0",
        ])
        .arg("-i")
        .arg(row.join("%d.png"))
        .args(how)
        .arg(&to)
        .status();
    match done.is_ok_and(|s| s.success()) {
        true => Ok(Some(to)),
        false => Err("The pictures could not be made into a film.".into()),
    }
}

pub(super) fn bring(out: &Path, shelf: &Path) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    for p in inside(out) {
        let file = match p.is_dir() {
            true => film(&p)?,
            false => Some(p).filter(|p| {
                let e = ending(p);
                [&STILL[..], &MOVING, &SOLID].concat().contains(&e.as_str())
            }),
        };
        if let Some(f) = file.filter(|_| ids.len() < MOST) {
            ids.push(add(shelf, &f)?.id);
        }
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::see_through;

    #[test]
    fn a_png_says_itself_whether_it_can_be_see_through() {
        let dir = std::env::temp_dir().join(format!("tcursor-clear-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (kind, clear) in [(png::ColorType::Rgb, false), (png::ColorType::Rgba, true)] {
            let at = dir.join("a.png");
            let mut e = png::Encoder::new(std::fs::File::create(&at).unwrap(), 2, 2);
            e.set_color(kind);
            let full = vec![9; 4 * kind.samples()];
            let mut w = e.write_header().unwrap();
            w.write_image_data(&full).unwrap();
            w.finish().unwrap();
            assert_eq!(see_through(&at), clear, "{kind:?}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
