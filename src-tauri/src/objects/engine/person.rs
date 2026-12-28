use super::ort::{Model, Runtime};
use super::planes;
use crate::objects::eyes::{Ask, Eyes, Told};
use crate::objects::find::Mask;
use crate::objects::packs;
use std::path::Path;
use std::rc::Rc;

const W: usize = 1280;
const H: usize = 768;
// Less than this share of the picture is nobody.
const SOMEBODY: f32 = 0.004;

// Whoever is in front of the camera, with every hair, from each picture alone.
pub struct Person {
    model: Model,
    size: (usize, usize),
    // Where the picture lies in what the model takes.
    to: [usize; 4],
}

// The largest box of this shape in the middle.
pub fn middle((w, h): (usize, usize)) -> [usize; 4] {
    let k = (W as f32 / w as f32).min(H as f32 / h as f32);
    let of = |v: usize, most: usize| ((v as f32 * k).round() as usize).clamp(1, most);
    let (w, h) = (of(w, W), of(h, H));
    [(W - w) / 2, (H - h) / 2, w, h]
}

impl Person {
    pub fn open(of: &Rc<Runtime>, folder: &Path, ask: &Ask) -> Result<Person, String> {
        let size = (ask.size.0 as usize, ask.size.1 as usize);
        Ok(Person {
            model: Model::open(of, &folder.join(packs::PEOPLE), &[])?,
            size,
            to: middle(size),
        })
    }
}

impl Eyes for Person {
    fn look(&mut self, rgb: &[u8], _: bool) -> Result<Told, String> {
        let pic = planes(rgb, self.size, (W, H), self.to, |_, v| v);
        let got = self.model.run(&[("rgb", &pic)], &["alpha"])?;
        let [x, y, w, h] = self.to;
        let all = &got.first().ok_or("The model gave nothing.")?.data;
        if all.len() != W * H {
            return Err("The model gave a picture of another size.".into());
        }
        let rows = (y..y + h).flat_map(|y| &all[y * W + x..y * W + x + w]);
        let px: Vec<u8> = rows
            .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect();
        let much = px.iter().map(|v| *v as f32).sum::<f32>() / 255.0;
        Ok(match much < SOMEBODY * px.len() as f32 {
            true => Told::Nothing,
            false => Told::There(Mask { w, h, px }),
        })
    }
}
