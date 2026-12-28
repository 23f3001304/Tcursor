use super::page::only_letters;
use super::{story, Board, Deep, Frame, Of, Thing};

const FIRST_S: f32 = 1.5;
const LONGEST_S: f32 = 5.0;
const MOST_WORDS: usize = 9;
// How much of the sheet's width or height the largest thing should fill.
const LARGE: f32 = 0.6;
const SAME: f32 = 0.6;
const NEAR_MIDDLE: f32 = 0.09;

fn seen(t: &Thing, sheet: [f32; 2]) -> [f32; 4] {
    let [x, y, w, h] = t.at;
    [
        x.clamp(0.0, sheet[0]) / sheet[0],
        y.clamp(0.0, sheet[1]) / sheet[1],
        (x + w).clamp(0.0, sheet[0]) / sheet[0],
        (y + h).clamp(0.0, sheet[1]) / sheet[1],
    ]
}

fn size([l, t, r, b]: [f32; 4]) -> f32 {
    (r - l).max(0.0) * (b - t).max(0.0)
}

fn largest(f: &Frame, sheet: [f32; 2], letters: bool) -> Option<[f32; 4]> {
    let own = f.things.iter().filter(|t| (t.of == Of::Letters) == letters);
    let whole = |b: &[f32; 4]| size(*b) < 0.9;
    let all = own.map(|t| seen(t, sheet)).filter(whole);
    all.max_by(|a, b| size(*a).total_cmp(&size(*b)))
}

// How much two boxes are the same one, 0 to 1.
fn alike(a: Option<[f32; 4]>, b: Option<[f32; 4]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            let both = [
                a[0].max(b[0]),
                a[1].max(b[1]),
                a[2].min(b[2]),
                a[3].min(b[3]),
            ];
            size(both) / (size(a) + size(b) - size(both)).max(1e-4) > SAME
        }
        (None, None) => true,
        _ => false,
    }
}

fn names<'a>(all: impl Iterator<Item = &'a Frame>) -> Vec<&'a str> {
    all.map(|f| f.id.as_str()).collect()
}

fn joins(b: &Board, out: &mut Vec<String>) {
    for (i, two) in b.frames.windows(2).enumerate() {
        let (a, z) = (&two[0], &two[1]);
        if b.over(i).is_empty() {
            out.push(format!(
                "{} to {}: nothing goes over. Let one thing stay, travel or turn into another one: the same id in both frames, or \"becomes\". A hard cut too keeps one thing in its place.",
                a.id, z.id
            ));
        } else if a.next.trim().is_empty() {
            out.push(format!(
                "{} to {}: say in \"next\" how it turns.",
                a.id, z.id
            ));
        }
        let same = |letters| alike(largest(a, b.sheet, letters), largest(z, b.sheet, letters));
        if same(true) && same(false) {
            out.push(format!(
                "{} and {} are laid out alike. Change the size, the side or how near the camera is.",
                a.id, z.id
            ));
        }
        if z.at - a.at > LONGEST_S {
            out.push(format!(
                "{} to {}: {:.1} s with no main frame between them. What is new in the middle?",
                a.id,
                z.id,
                z.at - a.at
            ));
        }
    }
}

fn shares(b: &Board, out: &mut Vec<String>) {
    let n = b.frames.len();
    let mut more = |of: Vec<&str>, share: f32, say: &str| {
        if of.len() as f32 > n as f32 * share && n > 2 {
            out.push(format!("{}: {say}", of.join(", ")));
        }
    };
    let all = || b.frames.iter();
    more(
        names(all().filter(|f| only_letters(f))),
        0.34,
        "letters and nothing else. That is a row of slides: put the words into the picture, or let them be the picture.",
    );
    let flat =
        |f: &&Frame| f.things.len() < 2 || f.things.iter().all(|t| t.deep == f.things[0].deep);
    more(
        names(all().filter(flat)),
        0.34,
        "one plane only. Put something close to the eye in \"front\" and something far away at the \"back\".",
    );
    let middle = |f: &&Frame| {
        let main = largest(f, b.sheet, false).or(largest(f, b.sheet, true));
        main.is_some_and(|[l, _, r, _]| ((l + r) * 0.5 - 0.5).abs() < NEAR_MIDDLE)
    };
    more(
        names(all().filter(middle)),
        0.5,
        "the main thing stands in the middle. Move it to a side, cut it off at the edge, or go so near that it fills everything.",
    );
    more(
        names(all().filter(|f| f.to.is_none())),
        0.5,
        "the camera stands still. Say in \"to\" where it goes.",
    );
    let plain = |f: &&Frame| {
        let own = f.things.iter().filter(|t| t.of != Of::Letters);
        let shapes = own.clone().filter(|t| matches!(t.of, Of::Shape | Of::Line));
        own.clone().count() > 0 && shapes.count() == own.count()
    };
    more(
        names(all().filter(plain)),
        0.34,
        "made of plain shapes only. Real things out of shapes look like clip art: use a photo, a body, data, an interface or light.",
    );
}

// What is weak about a sketch, before anybody has drawn a film from it.
pub fn notes(b: &Board) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(f) = b.frames.first().filter(|f| f.at > FIRST_S) {
        out.push(format!(
            "{} comes at {:.1} s. The first main frame has to stand within {FIRST_S} s.",
            f.id, f.at
        ));
    }
    story::notes(b, &mut out);
    joins(b, &mut out);
    shares(b, &mut out);
    for (i, f) in b.frames.iter().enumerate() {
        let letters = f.things.iter().filter(|t| t.of == Of::Letters);
        let words: usize = letters.map(|t| t.say.split_whitespace().count()).sum();
        if words > MOST_WORDS {
            out.push(format!(
                "{}: {words} words are too many for one frame.",
                f.id
            ));
        }
        let fills = f.things.iter().any(|t| {
            let [l, u, r, d] = seen(t, b.sheet);
            !(t.of == Of::Light && t.deep == Deep::Back) && (r - l).max(d - u) >= LARGE
        });
        // The last frame may be a small thing on a calm ground.
        if !fills && i + 1 < b.frames.len() {
            out.push(format!("{}: nothing is large in it.", f.id));
        }
    }
    out
}
