use crate::ai::screen::Area;
use crate::ports::words::Word;

// A gap this many times as wide as the letters are high starts something new.
const APART: f32 = 1.3;
// Lines closer than this, against the taller one, belong together.
const CLOSE: f32 = 0.75;
const SHIFT: f32 = 0.7;

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub at: Area,
    pub text: String,
    // The lowest line, which the next one is measured against.
    last: Area,
}

fn area(w: &Word, (pw, ph): (f32, f32)) -> Area {
    Area::of([w.x / pw, w.y / ph, w.w / pw, w.h / ph])
}

// The smallest surface something lies on, by its number.
fn on(at: &Area, panels: &[Area]) -> Option<usize> {
    let holds = panels
        .iter()
        .enumerate()
        .filter(|(_, p)| at.inside(p) > 0.9);
    holds
        .min_by(|a, b| a.1.size().total_cmp(&b.1.size()))
        .map(|(i, _)| i)
}

// Lines as they were read, cut where a wide gap or the edge of a surface lies between two words.
fn pieces(lines: &[Vec<Word>], size: (f32, f32), panels: &[Area]) -> Vec<(Area, String)> {
    let mut out: Vec<(Area, String)> = Vec::new();
    for line in lines {
        let tall = line.iter().map(|w| w.h).fold(0.0, f32::max);
        let mut end: Option<(f32, Option<usize>)> = None;
        for w in line.iter().filter(|w| !w.text.trim().is_empty()) {
            let at = area(w, size);
            let place = on(&at, panels);
            let goes_on = end.is_some_and(|(x, p)| w.x - x <= tall * APART && p == place);
            match out.last_mut().filter(|_| goes_on) {
                Some((a, text)) => (*a, *text) = (a.with(&at), format!("{text} {}", w.text)),
                None => out.push((at, w.text.clone())),
            }
            end = Some((w.x + w.w, place));
        }
    }
    out
}

// Headings with the line below them, paragraphs, labels with their figure.
pub fn blocks(lines: &[Vec<Word>], pw: f32, ph: f32, panels: &[Area]) -> Vec<Block> {
    let mut all = pieces(lines, (pw, ph), panels);
    all.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    let mut out: Vec<Block> = Vec::new();
    for (at, text) in all {
        let goes_on = |b: &&mut Block| {
            let tall = at.h.max(b.last.h);
            let gap = at.y - b.last.bottom();
            let shift = tall * SHIFT * ph / pw;
            let left = (at.x - b.last.x).abs() < shift;
            let middle = (at.middle()[0] - b.last.middle()[0]).abs() < shift;
            (-0.3 * tall..=tall * CLOSE).contains(&gap)
                && (left || middle)
                && on(&at, panels) == on(&b.last, panels)
        };
        match out.iter_mut().find(goes_on) {
            Some(b) => {
                (b.at, b.last) = (b.at.with(&at), at);
                b.text = format!("{} {text}", b.text);
            }
            None => out.push(Block { at, text, last: at }),
        }
    }
    out
}
