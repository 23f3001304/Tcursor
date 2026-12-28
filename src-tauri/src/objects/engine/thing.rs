use super::ort::{Model, Runtime, Tensor};
use super::planes;
use crate::objects::eyes::{Ask, Eyes, Told};
use crate::objects::fetch;
use crate::objects::find::Mask;
use serde::Deserialize;
use std::collections::VecDeque;
use std::path::Path;
use std::rc::Rc;

// Sizes of the model: its picture, its mask, and the fields its memory has.
const SIDE: usize = 1024;
const MASK: usize = 256;
const FIELDS: usize = 64 * 64;
const WIDE: usize = 64;
const DEEP: usize = 256;
// How many pictures it looks back at, the one that was pointed at included, and how many short notes of them.
const BACK: usize = 7;
const NOTES: usize = 16;

const PLACES: [&str; 5] = [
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
    // For each step back a row of numbers that says how long ago it was.
    memory_temporal_positional_encoding: Vec<Vec<f32>>,
}

// What it remembers of one picture.
struct Seen {
    fields: Vec<f32>,
    place: Vec<f32>,
    note: Vec<f32>,
}

// Finds a thing where it was pointed at and follows it from picture to picture (SAM 2.1).
pub struct Thing {
    encoder: Model,
    decoder: Model,
    attention: Model,
    memory: Model,
    ages: Model,
    known: Constants,
    ask: Ask,
    first: Option<Seen>,
    // The newest first.
    last: VecDeque<Seen>,
    since: usize,
}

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

// Which of `have` pictures stand at the places of the memory, the newest first. With too few of them the oldest
// stands in for the rest.
pub fn back(have: usize, places: usize) -> impl Iterator<Item = usize> {
    (0..places).map(move |i| i.min(have.saturating_sub(1)))
}

impl Thing {
    pub fn open(of: &Rc<Runtime>, folder: &Path, ask: &Ask) -> Result<Thing, String> {
        let model = |name: &str| Model::open(of, &folder.join(name));
        let text = std::fs::read(folder.join(fetch::CONSTANTS)).map_err(|e| e.to_string())?;
        let known: Constants = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        let ages = &known.memory_temporal_positional_encoding;
        if ages.len() != BACK || ages.iter().any(|a| a.len() != WIDE) {
            return Err("The file with the constants belongs to another model.".into());
        }
        Ok(Thing {
            encoder: model(fetch::ENCODER)?,
            decoder: model(fetch::DECODER)?,
            attention: model(fetch::ATTENTION)?,
            memory: model(fetch::MEMORY)?,
            ages: model(fetch::AGES)?,
            known,
            ask: ask.clone(),
            first: None,
            last: VecDeque::new(),
            since: 0,
        })
    }

    // Where somebody pointed, in points of its picture. A box is said with its two corners.
    fn pointed(&self) -> (Vec<f32>, Vec<f32>) {
        let side = SIDE as f32;
        let corners = self
            .ask
            .rect
            .iter()
            .flat_map(|[x, y, w, h]| [[*x, *y, 2.0], [x + w, y + h, 3.0]]);
        let all: Vec<[f32; 3]> = corners.chain(self.ask.points.iter().copied()).collect();
        let places = all.iter().flat_map(|p| [p[0] * side, p[1] * side]);
        (places.collect(), all.iter().map(|p| p[2]).collect())
    }

    // The picture with what is remembered of the ones before.
    fn remembered(
        &self,
        first: &Seen,
        features: &Tensor,
        place: &Tensor,
    ) -> Result<Tensor, String> {
        let ages = &self.known.memory_temporal_positional_encoding;
        let last = |i: usize| self.last.get(i).unwrap_or(first);
        let mut all = vec![(first, BACK - 1)];
        all.extend(
            back(self.last.len(), BACK - 1).map(|i| match self.last.is_empty() {
                true => (first, BACK - 1),
                false => (last(i), i),
            }),
        );
        let (mut memory, mut places) = (Vec::new(), Vec::new());
        for (seen, age) in all {
            memory.extend_from_slice(&seen.fields);
            let rows = seen.place.chunks_exact(WIDE);
            places.extend(rows.flat_map(|r| r.iter().zip(&ages[age]).map(|(a, b)| a + b)));
        }
        let mut ago = vec![self.since as f32];
        memory.extend_from_slice(&first.note);
        for i in back(self.last.len(), NOTES - 1) {
            memory.extend_from_slice(&last(i).note);
            ago.push(match self.last.is_empty() {
                true => self.since as f32,
                false => (i + 1) as f32,
            });
        }
        let most = (NOTES - 1) as f32;
        let ago = tensor(&[NOTES as i64], ago.iter().map(|v| v / most).collect());
        let ages = self
            .ages
            .run(&[("normalized_diffs", &ago)], &["pointer_pos"])?;
        // A note is as long as four fields.
        for row in ages[0].data.chunks_exact(WIDE) {
            (0..DEEP / WIDE).for_each(|_| places.extend_from_slice(row));
        }
        let long = (memory.len() / WIDE) as i64;
        let own = |t: &Tensor| tensor(&[FIELDS as i64, 1, DEEP as i64], by_field(&t.data, FIELDS));
        let got = self.attention.run(
            &[
                ("current_vision_features", &own(features)),
                ("current_vision_position_embeddings", &own(place)),
                ("memory", &tensor(&[long, 1, WIDE as i64], memory)),
                ("memory_pos", &tensor(&[long, 1, WIDE as i64], places)),
            ],
            &["conditioned_feats"],
        )?;
        let got = got.into_iter().next().ok_or("The model gave nothing.")?;
        let g = (FIELDS as f32).sqrt() as i64;
        Ok(tensor(&[1, DEEP as i64, g, g], got.data))
    }
}

impl Eyes for Thing {
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        let size = (self.ask.size.0 as usize, self.ask.size.1 as usize);
        let (mean, std) = (self.known.image_mean, self.known.image_std);
        let whole = [0, 0, SIDE, SIDE];
        let pic = planes(rgb, size, (SIDE, SIDE), whole, |c, v| {
            (v - mean[c]) / std[c]
        });
        let mut seen = self.encoder.run(&[("pixel_values", &pic)], &PLACES)?;
        let sizes = [
            [1, 32, 256, 256],
            [1, 64, 128, 128],
            [1, 256, 64, 64],
            [1, 256, 64, 64],
            [1, 256, 64, 64],
        ];
        for (t, s) in seen.iter_mut().zip(sizes) {
            t.shape = s.to_vec();
        }
        let [fine, middle, coarse, alone, place] = &seen[..] else {
            return Err("The model gave too little.".into());
        };
        self.since += 1;
        let before = self.first.as_ref().filter(|_| !first);
        let (on, points, labels) = match before {
            Some(was) => (
                self.remembered(was, coarse, place)?,
                vec![0.0, 0.0],
                vec![-1.0],
            ),
            None => {
                let (points, labels) = self.pointed();
                (alone.clone(), points, labels)
            }
        };
        let many = labels.len() as i64;
        let got = self.decoder.run(
            &[
                ("feats0", fine),
                ("feats1", middle),
                ("feats2_cond", &on),
                ("input_points", &tensor(&[1, 1, many, 2], points)),
                ("input_labels", &tensor(&[1, 1, many], labels)),
            ],
            &[
                "low_res_mask",
                "high_res_mask",
                "object_score_logits",
                "object_pointer",
            ],
        )?;
        let [small, large, there, note] = &got[..] else {
            return Err("The model gave too little.".into());
        };
        let side = SIDE as i64;
        let kept = self.memory.run(
            &[
                ("feats2", coarse),
                (
                    "high_res_mask",
                    &tensor(&[1, 1, side, side], large.data.clone()),
                ),
                ("object_score_logits", &tensor(&[1, 1], there.data.clone())),
                (
                    "binarize",
                    &tensor(&[], vec![before.is_none() as u8 as f32]),
                ),
            ],
            &["memory_tokens", "memory_pos"],
        )?;
        let [fields, places] = &kept[..] else {
            return Err("The model gave too little.".into());
        };
        let own = Seen {
            fields: fields.data.clone(),
            place: places.data.clone(),
            note: note.data.clone(),
        };
        match before.is_none() {
            true => (self.first, self.since) = (Some(own), 0),
            false => self.last.push_front(own),
        }
        if self.since == 0 {
            self.last.clear();
        }
        self.last.truncate(NOTES - 1);
        if there.data[0] <= 0.0 || small.data.len() != MASK * MASK {
            return Ok(Told::Nothing);
        }
        let share = |v: &f32| (255.0 / (1.0 + (-v).exp())).round() as u8;
        Ok(Told::There(Mask {
            w: MASK,
            h: MASK,
            px: small.data.iter().map(share).collect(),
        }))
    }
}
