use super::edge;
use super::roll::{nth_at, Look, Roll};
use super::surface::Sight;
use crate::edit::object::{Kind, Object, Of};
use crate::export::preview::{base64_encode, png_encode};
use crate::objects::eyes::{Ask, Eyes, Told};
use crate::objects::watch::Watch;
use crate::session::paths::ProjectPaths;
use anyhow::{anyhow, Result};

// One picture of the recording, and how much of each point belongs to the object.
pub struct Glimpse {
    // The object with everything that was read off the picture.
    pub object: Object,
    pub size: (u32, u32),
    pub rgb: Vec<u8>,
    pub shape: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct How {
    // Only the sides of what the screen shows can be found: the models are not there.
    pub plain: bool,
    // Somebody has just pointed there: a click on a card is the card, and the exact sides of a box and how round its
    // corners are are read off the picture.
    pub corners: bool,
}

// Whether this is one click on the recorded screen. A second one says that the first did not find the right thing.
fn one_click(o: &Object) -> Option<[f32; 2]> {
    match o.points[..] {
        [[x, y, on]] if o.kind == Kind::Thing && o.rect.is_none() && on > 0.5 => Some([x, y]),
        _ => None,
    }
}

// A card or a button of the recorded screen needs no model: its sides are where the picture changes.
fn read_off(o: &mut Object, how: How, s: Sight) -> Result<()> {
    let on = o.points.iter().rev().find(|p| p[2] > 0.5);
    let found = match (o.kind, how.plain, on) {
        (Kind::Thing, true, Some(p)) => {
            let found = s.under([p[0], p[1]]);
            Some(found.ok_or_else(|| {
                anyhow!("Nothing with a clear edge is there. Draw a box around it.")
            })?)
        }
        _ => one_click(o).and_then(|at| s.on_page(at)),
    };
    if found.is_some() {
        (o.kind, o.rect, o.points) = (Kind::Box, found, Vec::new());
    }
    if let (Kind::Box, Some(rect), true) = (o.kind, o.rect, how.corners) {
        let rect = s.exact(rect);
        (o.rect, o.round) = (Some(rect), s.corners(rect));
    }
    Ok(())
}

type Picture = ((u32, u32), Vec<u8>);

fn picture(paths: &ProjectPaths, o: &Object, look: Look) -> Result<Picture> {
    let roll = Roll::open(paths, o, look)?;
    let mut rgb = Vec::new();
    let at = nth_at(o.at_ms.min(roll.all_ms.saturating_sub(1)));
    roll.run(at, at, &mut |_, px| {
        rgb = px.to_vec();
        Ok(false)
    })?;
    match rgb.is_empty() {
        true => Err(anyhow!("There is no picture at that moment.")),
        false => Ok((roll.size, rgb)),
    }
}

// What an object looks like in the one picture where somebody points at it.
pub fn glimpse(
    paths: &ProjectPaths,
    o: &Object,
    how: How,
    w: &Watch,
    eyes: impl FnOnce(Ask) -> Result<Box<dyn Eyes>, String>,
) -> Result<Glimpse, String> {
    let work = || -> Result<Glimpse> {
        let mut o = o.clone();
        let (mut size, mut rgb) = ((0, 0), Vec::new());
        let clicked = how.corners && one_click(&o).is_some();
        if o.of == Of::Screen && (how.plain || o.kind == Kind::Box || clicked) {
            (size, rgb) = picture(paths, &o, Look::Sharp)?;
            let (w, h) = (size.0 as i32, size.1 as i32);
            read_off(&mut o, how, Sight { px: &rgb, w, h })?;
        }
        if rgb.is_empty() || o.kind != Kind::Box {
            (size, rgb) = picture(paths, &o, Look::Colour)?;
        }
        w.check().map_err(|e| anyhow!(e))?;
        let all = (size.0 as usize, size.1 as usize);
        let shape = match (o.kind, o.rect) {
            (Kind::Box, Some(rect)) => boxed(rect, o.round, all),
            _ => {
                let mut eyes = eyes(Ask::of(&o, size)).map_err(|e| anyhow!(e))?;
                match eyes.look(&rgb, true).map_err(|e| anyhow!(e))? {
                    Told::There(mask) => edge::whole(&rgb, all, &mask),
                    Told::Nothing => vec![0; all.0 * all.1],
                }
            }
        };
        Ok(Glimpse {
            object: o,
            size,
            rgb,
            shape,
        })
    };
    work().map_err(|e| e.to_string())
}

// A box with round corners. `round` is in points of a picture 1080 high.
fn boxed([x, y, bw, bh]: [f32; 4], round: f32, (w, h): (usize, usize)) -> Vec<u8> {
    let (w, h) = (w as f32, h as f32);
    let half = [bw * w / 2.0, bh * h / 2.0];
    let mid = [x * w + half[0], y * h + half[1]];
    let r = (round * h / 1080.0).min(half[0]).min(half[1]);
    let at = |i: usize| {
        let p = [(i as f32 % w).floor() + 0.5, (i as f32 / w).floor() + 0.5];
        let q = [0, 1].map(|k| (p[k] - mid[k]).abs() - half[k] + r);
        let far = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - r;
        ((0.5 - far).clamp(0.0, 1.0) * 255.0) as u8
    };
    (0..(w * h) as usize).map(at).collect()
}

impl Glimpse {
    // Whether there is more of it than a few stray points.
    pub fn seen(&self) -> bool {
        self.shape.iter().filter(|v| **v > 127).count() > 16
    }

    // Only the shape, white on nothing, as the address of a picture.
    pub fn lit(&self) -> Option<String> {
        let px: Vec<u8> = self.shape.iter().flat_map(|v| [*v; 4]).collect();
        let png = png_encode(&px, self.size.0, self.size.1).ok()?;
        Some(format!("data:image/png;base64,{}", base64_encode(&png)))
    }
}

#[cfg(test)]
#[path = "glimpse_tests.rs"]
mod tests;
