// The models that find objects. They run in a program of their own (`eyes`).
mod ort;
mod person;
mod sure;
mod thing;

use super::eyes::{Ask, Eyes};
use super::packs;
use crate::card::{self, Need, Way};
use crate::edit::object::Kind;
use crate::packs::within;
use ort::{Runtime, Tensor};
use std::path::Path;
use sure::Sure;

// In MiB. Measured with the real models on Vulkan: following a thing takes 1700 to 2000, the library included. The
// rest is a margin. The model for people is much smaller and was not measured alone.
const NEED: Need = Need {
    least: 2400,
    most: 2400,
};

// Slower on the processor, but it finds the same.
pub fn open(folder: &Path, ask: &Ask) -> Result<Box<dyn Eyes>, String> {
    let room = !matches!(card::way(NEED), Way::Full(_));
    // A trial can be told to keep off the card while somebody else needs it.
    #[cfg(test)]
    let room = room && std::env::var_os("TCURSOR_SMALL_CHIP").is_none();
    let (folder, ask) = (folder.to_path_buf(), ask.clone());
    let sure = Sure::begin(room, Box::new(move |on_card| load(&folder, &ask, on_card)))?;
    Ok(Box::new(sure))
}

fn load(folder: &Path, ask: &Ask, on_card: bool) -> Result<Box<dyn Eyes>, String> {
    let library = |of: &str, name: &str| {
        let all = within(&folder.join(of), name);
        all.ok_or_else(|| format!("{name} is missing. Fetch the models again."))
    };
    let card = match on_card {
        true => Some(library(packs::CARD, packs::CARD_LIBRARY)?),
        false => None,
    };
    let of = Runtime::open(
        &library(packs::RUNTIME, packs::RUNTIME_LIBRARY)?,
        card.as_deref(),
    )?;
    Ok(match ask.kind {
        Kind::Person => Box::new(person::Person::open(&of, folder, ask)?),
        _ => Box::new(thing::Thing::open(&of, folder, ask)?),
    })
}

// A picture as the models take it: one plane for each colour, `w` by `h` points. The picture fills the box `to`
// (left, top, width and height) and its borders go on around it.
fn planes(
    rgb: &[u8],
    (pw, ph): (usize, usize),
    (w, h): (usize, usize),
    to: [usize; 4],
    each: impl Fn(usize, f32) -> f32 + Sync,
) -> Tensor {
    use rayon::prelude::*;
    let line = |i: usize, from: usize, long: usize, all: usize| {
        let v = (i as f32 + 0.5 - from as f32) / long as f32 * all as f32 - 0.5;
        let v = v.clamp(0.0, (all - 1) as f32);
        (v as usize, (v as usize + 1).min(all - 1), v.fract())
    };
    let across: Vec<_> = (0..w).map(|x| line(x, to[0], to[2], pw)).collect();
    let mut data = vec![0.0; w * h * 3];
    data.par_chunks_mut(w).enumerate().for_each(|(row, out)| {
        let (c, y) = (row / h, row % h);
        let (y0, y1, fy) = line(y, to[1], to[3], ph);
        let px = |x: usize, y: usize| rgb[(y * pw + x) * 3 + c] as f32 / 255.0;
        for (o, (x0, x1, fx)) in out.iter_mut().zip(&across) {
            let row = |y: usize| px(*x0, y) * (1.0 - fx) + px(*x1, y) * fx;
            *o = each(c, row(y0) * (1.0 - fy) + row(y1) * fy);
        }
    });
    Tensor {
        shape: vec![1, 3, h as i64, w as i64],
        data,
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
