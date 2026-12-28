use crate::ai::director::draft::time::say;
use crate::ai::director::eyes::sheet::{sheet, Cell};
use crate::ai::director::eyes::Frame;
use crate::shelf::{self, Asset, Image, Kind};

// The most things of one run that are shown, and the moments of a film: from its first picture to its last.
const MOST: usize = 4;
const MOMENTS: [f32; 6] = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
// What is see-through stands on this grey.
const GROUND: f32 = 128.0;

fn frame(i: &Image) -> Frame {
    let one = |p: &[u8]| {
        let under = GROUND * (1.0 - p[3] as f32 / 255.0);
        let tone = |v: u8| (v as f32 + under).min(255.0) as u8;
        [tone(p[2]), tone(p[1]), tone(p[0]), 255]
    };
    Frame {
        w: i.size[0] as u32,
        h: i.size[1] as u32,
        px: i.data.chunks_exact(4).flat_map(one).collect(),
    }
}

fn moments(a: &Asset) -> Vec<f32> {
    let last = a.frames.saturating_sub(1) as f32 / a.fps.max(1.0);
    match a.kind {
        Kind::Moving => MOMENTS.iter().map(|k| k * last).collect(),
        _ => vec![0.0],
    }
}

// What came out, for whoever wrote the script: a still as it is, a film as six of its moments on one sheet.
pub(super) fn proof(ids: &[String]) -> Vec<Vec<u8>> {
    let one = |id: &String| {
        let a = shelf::asset(id)?;
        let cell = |at: f32| {
            let (_, i) = shelf::image(id, at)?;
            Some(Cell {
                label: format!("{id}  {} s", say((at * 1000.0) as u32)),
                frame: frame(&i),
            })
        };
        sheet(moments(&a).into_iter().filter_map(cell).collect(), false).ok()
    };
    ids.iter().take(MOST).filter_map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_is_shown_from_its_first_picture_to_its_last() {
        let mut a = Asset {
            kind: Kind::Moving,
            frames: 91,
            fps: 30.0,
            ..Asset::default()
        };
        let all = moments(&a);
        assert_eq!((all.len(), all[0], all[5]), (6, 0.0, 3.0));
        a.kind = Kind::Picture;
        assert_eq!(moments(&a), [0.0]);
    }

    #[test]
    fn what_is_see_through_stands_on_grey() {
        let i = Image {
            size: [2, 1],
            data: vec![0, 0, 0, 0, 200, 100, 0, 255],
        };
        assert_eq!(frame(&i).px, [128, 128, 128, 255, 0, 100, 200, 255]);
    }
}
