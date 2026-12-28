use super::super::super::live::Live;
use super::super::cast::Cast;
use crate::edit::art::part::stage::Pin;
use crate::export::looks::core::space::smooth;
use crate::export::looks::ink::pen::turn::Turn;
use crate::export::looks::solid::draw::view::View;
use crate::export::looks::solid::place::{add, by, long, P3};
use crate::export::looks::solid::ray::hits;
use crate::export::looks::solid::{Eye, Place};
use std::sync::OnceLock;

// How wide the spot is of which one part after the other gets hidden, in parts of the picture, and at how many
// places in it one looks.
const WIDE: f32 = 0.014;
const LOOKS: usize = 24;

// A stage as it was drawn, for what lies flat on the sheet and holds on to something in it.
pub struct Held {
    pub cast: Cast,
    pub eye: Eye,
    pub root: Place,
    // The box that the picture fills on the sheet, and how the sheet lay there.
    pub on: [f32; 4],
    pub at: Turn,
    pub rooms: OnceLock<Vec<[P3; 2]>>,
}

impl Held {
    fn rooms(&self) -> &[[P3; 2]] {
        let all = || self.cast.things.iter().map(|t| t.mesh.room()).collect();
        self.rooms.get_or_init(all)
    }

    // Where the spot is in the box, and how much of it can be seen. `whole` is the id of the stage itself.
    pub fn spot(&self, pin: &Pin, whole: &str, l: &Live) -> Option<([f32; 2], f32)> {
        let off = [l.or(&pin.x, 0.0), -l.or(&pin.y, 0.0), l.or(&pin.z, 0.0)];
        let said = [&pin.x, &pin.y, &pin.z].iter().any(|n| n.is_some());
        let (p, own) = match pin.to == whole {
            true => (self.root.put(off), 0..0),
            false => {
                let k = self.cast.find(&pin.to, l.i)?;
                (k.place.put(off), k.things.clone())
            }
        };
        let [x, y, w, h] = self.on;
        let fine = 4096.0 / w.max(h);
        let view = View::of(&self.eye, (w * fine) as usize, (h * fine) as usize);
        let [px, py] = view.spot(view.place.put(p))?;
        let there = [px / fine, py / fine];
        // What leaves the picture fades at its edge.
        let edge = [there[0], w - there[0], there[1], h - there[1]];
        let inside = smooth(
            edge.into_iter().fold(f32::MAX, f32::min),
            0.0,
            w.min(h) * 0.03,
        );
        if inside <= 0.0 {
            return None;
        }
        let back = view.place.undone();
        let eye = back.put(view.from(view.place.put(p)));
        let [right, up] = [0, 1].map(|c| back.column(c));
        let all = self.cast.things.iter().zip(self.rooms()).enumerate();
        let hidden = |from: P3| {
            all.clone().any(|(i, (t, room))| {
                let most = match own.contains(&i) {
                    // The middle of a thing lies in it. What is on its surface can turn away.
                    true if !said => return false,
                    true => 1,
                    false => 0,
                };
                t.skin.alpha > 0.6 && hits(t, room, from, eye) > most
            })
        };
        let free = (0..LOOKS).filter(|i| {
            let far = WIDE * ((*i as f32 + 0.5) / LOOKS as f32).sqrt();
            let (s, c) = (*i as f32 * 2.399_963).sin_cos();
            !hidden(add(p, add(by(right, far * c), by(up, far * s))))
        });
        let seen = free.count() as f32 / LOOKS as f32;
        debug_assert!(long(right) > 0.0);
        Some((
            [x + there[0], y + there[1]],
            inside * smooth(seen, 0.1, 0.9),
        ))
    }
}
