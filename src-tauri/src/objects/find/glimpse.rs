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
    // Read the exact sides of a box and how round its corners are off the picture.
    pub corners: bool,
}

// A card or a button of the recorded screen needs no model: its sides are where the picture changes.
fn read_off(o: &mut Object, how: How, s: Sight) -> Result<()> {
    let on = o.points.iter().rev().find(|p| p[2] > 0.5);
    if let Some(p) = on.filter(|_| how.plain && o.kind == Kind::Thing) {
        let found = s.under([p[0], p[1]]);
        o.rect =
            Some(found.ok_or_else(|| {
                anyhow!("Nothing with a clear edge is there. Draw a box around it.")
            })?);
        o.kind = Kind::Box;
        o.points = Vec::new();
    }
    if let (Kind::Box, Some(rect), true) = (o.kind, o.rect, how.corners) {
        let rect = s.exact(rect);
        (o.rect, o.round) = (Some(rect), s.corners(rect));
    }
    Ok(())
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
        let by_sides = o.of == Of::Screen && (how.plain || o.kind == Kind::Box);
        let look = if by_sides { Look::Sharp } else { Look::Colour };
        let roll = Roll::open(paths, o, look)?;
        let size = (roll.size.0 as usize, roll.size.1 as usize);
        let mut rgb = Vec::new();
        let at = nth_at(o.at_ms.min(roll.all_ms.saturating_sub(1)));
        roll.run(at, at, &mut |_, px| {
            rgb = px.to_vec();
            Ok(false)
        })?;
        if rgb.is_empty() {
            return Err(anyhow!("There is no picture at that moment."));
        }
        w.check().map_err(|e| anyhow!(e))?;
        let mut o = o.clone();
        if by_sides {
            let (w, h) = (roll.size.0 as i32, roll.size.1 as i32);
            read_off(&mut o, how, Sight { px: &rgb, w, h })?;
        }
        let shape = match (o.kind, o.rect) {
            (Kind::Box, Some(rect)) => boxed(rect, o.round, size),
            _ => {
                let mut eyes = eyes(Ask::of(&o, roll.size)).map_err(|e| anyhow!(e))?;
                match eyes.look(&rgb, true).map_err(|e| anyhow!(e))? {
                    Told::There(mask) => edge::whole(&rgb, size, &mask),
                    Told::Nothing => vec![0; size.0 * size.1],
                }
            }
        };
        Ok(Glimpse {
            object: o,
            size: roll.size,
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
