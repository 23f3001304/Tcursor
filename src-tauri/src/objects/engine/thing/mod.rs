mod decoder;
mod memory;
mod pick;

use super::ort::{Model, Runtime, Tensor};
use super::planes;
use crate::objects::eyes::{Ask, Eyes, Told};
use crate::objects::find::{Mask, Sight};
use crate::objects::packs;
use decoder::{Answer, Decoder, NOWHERE};
use memory::{Ages, Kept, Memory};
use pick::{whole, Look, Scene, MASK};
use rayon::prelude::*;
use serde::Deserialize;
use std::path::Path;
use std::rc::Rc;

// Sizes of the model: its picture, and the fields it divides it into.
const SIDE: usize = 1024;
const FIELDS: usize = 64 * 64;
const DEEP: usize = 256;

// What the first part of the model gives. The last one says where each field lies, and is the same for every picture.
const GIVES: [&str; 5] = [
    "feats0",
    "feats1",
    "feats2",
    "feats2_no_mem",
    "vision_pos_embed",
];

#[derive(Deserialize)]
struct Constants {
    image_mean: [f32; 3],
    image_std: [f32; 3],
    memory_temporal_positional_encoding: Vec<Vec<f32>>,
}

// Finds a thing where it was pointed at and follows it from picture to picture (SAM 2.1).
pub struct Thing {
    encoder: Model,
    decoder: Decoder,
    attention: Model,
    memory: Model,
    ages: Model,
    known: Constants,
    times: Ages,
    // Where each field lies, once a picture has been seen.
    lies: Option<Tensor>,
    ask: Ask,
    kept: Memory,
}

// What the model sees in one picture, from fine to coarse, and the coarse one for a picture without a memory.
type Seen = [Tensor; 4];

fn tensor(shape: &[i64], data: Vec<f32>) -> Tensor {
    Tensor {
        shape: shape.to_vec(),
        data,
    }
}

// From one plane after the other to one field after the other.
pub fn by_field(planes: &[f32], fields: usize) -> Vec<f32> {
    let deep = planes.len() / fields;
    let of = |f: usize| (0..deep).map(move |d| planes[d * fields + f]);
    (0..fields).flat_map(of).collect()
}

fn own(t: &Tensor) -> Tensor {
    tensor(&[FIELDS as i64, 1, DEEP as i64], by_field(&t.data, FIELDS))
}

// A mask at the size of the model's picture.
pub fn larger(mask: &[f32], from: usize, to: usize) -> Vec<f32> {
    let line = |i: usize| {
        let v = ((i as f32 + 0.5) * from as f32 / to as f32 - 0.5).clamp(0.0, (from - 1) as f32);
        (v as usize, (v as usize + 1).min(from - 1), v.fract())
    };
    let across: Vec<_> = (0..to).map(line).collect();
    let mut out = vec![0.0; to * to];
    out.par_chunks_mut(to).enumerate().for_each(|(y, out)| {
        let (y0, y1, fy) = line(y);
        for (o, (x0, x1, fx)) in out.iter_mut().zip(&across) {
            let row = |y: usize| mask[y * from + x0] * (1.0 - fx) + mask[y * from + x1] * fx;
            *o = row(y0) * (1.0 - fy) + row(y1) * fy;
        }
    });
    out
}

impl Thing {
    pub fn open(of: &Rc<Runtime>, folder: &Path, ask: &Ask) -> Result<Thing, String> {
        let model = |name: &str| Model::open(of, &folder.join(name), &[]);
        let text = std::fs::read(folder.join(packs::CONSTANTS)).map_err(|e| e.to_string())?;
        let mut known: Constants = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        let times = std::mem::take(&mut known.memory_temporal_positional_encoding);
        Ok(Thing {
            encoder: model(packs::ENCODER)?,
            decoder: Decoder::open(of, &folder.join(packs::DECODER))?,
            attention: model(packs::ATTENTION)?,
            memory: model(packs::MEMORY)?,
            ages: model(packs::AGES)?,
            known,
            times: Ages::new(times).ok_or("The constants belong to another model.")?,
            lies: None,
            ask: ask.clone(),
            kept: Memory::default(),
        })
    }

    fn seen(&mut self, rgb: &[u8]) -> Result<Seen, String> {
        let size = (self.ask.size.0 as usize, self.ask.size.1 as usize);
        let (mean, std) = (self.known.image_mean, self.known.image_std);
        let all = [0, 0, SIDE, SIDE];
        let pic = planes(rgb, size, (SIDE, SIDE), all, |c, v| (v - mean[c]) / std[c]);
        let wanted = &GIVES[..GIVES.len() - self.lies.is_some() as usize];
        let mut seen = self.encoder.run(&[("pixel_values", &pic)], wanted)?;
        if let Some(lies) = seen.get(4).map(own) {
            self.lies = Some(lies);
        }
        seen.truncate(4);
        let sizes = [[32, 256], [64, 128], [256, 64], [256, 64]];
        for (t, [deep, side]) in seen.iter_mut().zip(sizes) {
            t.shape = vec![1, deep, side, side];
        }
        seen.try_into()
            .map_err(|_| "The model gave too little.".into())
    }

    // The picture with what is remembered of the ones before.
    fn remembered(&self, [_, _, coarse, _]: &Seen) -> Result<Tensor, String> {
        let aged = |ago: &Tensor| {
            let got = self
                .ages
                .run(&[("normalized_diffs", ago)], &["pointer_pos"])?;
            got.into_iter()
                .next()
                .ok_or("The model gave nothing.".to_string())
        };
        let [memory, places] = self.kept.told(&self.times, aged)?;
        let lies = self.lies.as_ref().ok_or("No picture was seen.")?;
        let got = self.attention.run(
            &[
                ("current_vision_features", &own(coarse)),
                ("current_vision_position_embeddings", lies),
                ("memory", &memory),
                ("memory_pos", &places),
            ],
            &["conditioned_feats"],
        )?;
        let got = got.into_iter().next().ok_or("The model gave nothing.")?;
        Ok(tensor(&[1, DEEP as i64, 64, 64], got.data))
    }

    fn pointed(&self, rgb: &[u8], seen: &Seen) -> Result<(Look, f32), String> {
        let side = SIDE as f32;
        let Ask {
            points, rect, size, ..
        } = &self.ask;
        let corners = rect.iter();
        let corners = corners.flat_map(|[x, y, w, h]| [[*x, *y, 2.0], [x + w, y + h, 3.0]]);
        let all = corners.chain(points.iter().copied());
        let all: Vec<[f32; 3]> = all.map(|[x, y, v]| [x * side, y * side, v]).collect();
        let (w, h) = (size.0 as i32, size.1 as i32);
        let page = Sight { px: rgb, w, h }.is_page();
        let the_whole = means_all(&self.ask, page);
        let Answer {
            own,
            there,
            all: four,
        } = self.decoder.answer(seen, &seen[3], &all, the_whole)?;
        if !the_whole {
            return Ok((own, there));
        }
        let clicks: Vec<[f32; 2]> = points.iter().map(|p| [p[0], p[1]]).collect();
        let scene = Scene {
            clicks: &clicks,
            page,
            wide: w as f32 / h as f32,
        };
        let got = whole(four, &scene, |sides| {
            let [l, t, r, b] = sides.map(|v| (v * SIDE / MASK) as f32);
            let mut at = vec![[l, t, 2.0], [r, b, 3.0]];
            at.extend(&all);
            Ok(self.decoder.answer(seen, &seen[3], &at, false)?.own)
        })?;
        Ok((got.unwrap_or(own), there))
    }

    fn kept(&self, coarse: &Tensor, look: &Look, there: f32, first: bool) -> Result<Kept, String> {
        let side = SIDE as i64;
        let mask = tensor(&[1, 1, side, side], larger(&look.mask, MASK, SIDE));
        let kept = self.memory.run(
            &[
                ("feats2", coarse),
                ("high_res_mask", &mask),
                ("object_score_logits", &tensor(&[1, 1], vec![there])),
                ("binarize", &tensor(&[], vec![first as u8 as f32])),
            ],
            &["memory_tokens", "memory_pos"],
        )?;
        let [fields, place] =
            <[Tensor; 2]>::try_from(kept).map_err(|_| "The model gave nothing.")?;
        Ok(Kept {
            fields: fields.data,
            place: place.data,
            note: look.note.clone(),
        })
    }
}

// Clicks that only add mean the whole thing. A box, or a click that takes away, means just what the model finds for it.
// So do two clicks on a page: with one of them somebody has got the card, and now means something on it.
fn means_all(ask: &Ask, page: bool) -> bool {
    let adds = ask.rect.is_none() && ask.points.iter().all(|p| p[2] > 0.5);
    adds && !(page && ask.points.len() > 1)
}

// Whether the thing is really there. INVARIANT: only both numbers together say so. When it is gone the model still
// likes to find something else, and then its own score of that is low.
fn is_there(there: f32, score: f32) -> bool {
    const SURE: f32 = 0.7;
    score / (1.0 + (-there).exp()) > SURE
}

impl Eyes for Thing {
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        if first {
            self.kept = Memory::default();
        } else if self.kept.is_empty() {
            return Ok(Told::Nothing);
        }
        let seen = self.seen(rgb)?;
        let (look, there) = match first {
            true => self.pointed(rgb, &seen)?,
            false => {
                let on = self.remembered(&seen)?;
                let got = self.decoder.answer(&seen, &on, &[NOWHERE], false)?;
                (got.own, got.there)
            }
        };
        if there <= 0.0 || !first && !is_there(there, look.score) {
            // What is remembered stays as it was, so that the thing is known again when it comes back.
            return Ok(Told::Nothing);
        }
        let kept = self.kept(&seen[2], &look, there, first)?;
        match first {
            true => self.kept.begin(kept),
            false => self.kept.add(kept),
        }
        let share = |v: &f32| (255.0 / (1.0 + (-v).exp())).round() as u8;
        Ok(Told::There(Mask {
            w: MASK,
            h: MASK,
            px: look.mask.iter().map(share).collect(),
        }))
    }
}

#[cfg(test)]
#[path = "thing_tests.rs"]
mod tests;
