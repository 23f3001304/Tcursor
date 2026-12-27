pub mod lettering;
pub mod plain;
pub mod surfaces;

use super::{Area, Sort, Thing};
use lettering::Block;

const NAME_MAX: usize = 60;
// Words that fill this much of a surface are what it is there for: a button, a row, a tab.
const SMALL: f32 = 0.03;
const TINY: f32 = 0.004;

fn short(text: &str) -> String {
    if text.chars().count() <= NAME_MAX {
        return text.to_string();
    }
    let cut: String = text.chars().take(NAME_MAX - 3).collect();
    format!("{}...", cut.trim_end())
}

fn name(at: &Area, blocks: &[Block]) -> String {
    let mut on: Vec<&Block> = blocks.iter().filter(|b| b.at.inside(at) > 0.9).collect();
    // In reading order: what stands about as high comes from left to right.
    on.sort_by_key(|b| ((b.at.middle()[1] * 40.0) as u32, (b.at.x * 1000.0) as u32));
    let said: Vec<&str> = on.iter().map(|b| b.text.as_str()).collect();
    short(&said.join(", "))
}

// Everything on the screen under one roof. Words that are all a small surface says belong to it.
pub fn things(panels: Vec<Area>, pictures: Vec<Area>, blocks: Vec<Block>) -> Vec<Thing> {
    let of = |all: Vec<Area>, sort: Sort| {
        let one = |at: Area| Thing {
            name: name(&at, &blocks),
            at,
            sort,
        };
        all.into_iter().map(one).collect::<Vec<_>>()
    };
    let mut out = of(panels, Sort::Panel);
    // The ground of a few letters is no picture.
    let letters = |a: &Area| blocks.iter().any(|b| b.at.meet(a).size() > 0.18 * a.size());
    let pictures = pictures
        .into_iter()
        .filter(|a| a.size() > TINY || !letters(a))
        .collect();
    out.extend(of(pictures, Sort::Picture));
    let owned = |b: &Block| {
        out.iter()
            .any(|t| t.sort == Sort::Panel && t.at.size() < SMALL && b.at.inside(&t.at) > 0.9)
    };
    let free: Vec<Thing> = blocks
        .iter()
        .filter(|b| !owned(b))
        .map(|b| Thing {
            at: b.at,
            sort: Sort::Words,
            name: short(&b.text),
        })
        .collect();
    out.extend(free);
    out
}
