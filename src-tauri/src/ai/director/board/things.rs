use super::pencil::{frame, oval, Edges, Paper, Pencil, Tone, P};
use super::{Deep, Of, Thing};
use crate::edit::art::shape::read::read;

pub const LEAD: Tone = [38, 40, 46];
const LABEL_PX: f32 = 14.0;
const PAPER: Tone = [250, 248, 243];

// From the sheet to a place on the paper.
#[derive(Clone, Copy)]
pub struct Spot {
    pub at: P,
    pub by: f32,
}

impl Spot {
    pub fn edges(&self, b: [f32; 4]) -> Edges {
        let x = self.at[0] + b[0] * self.by;
        let y = self.at[1] + b[1] * self.by;
        [x, y, x + b[2] * self.by, y + b[3] * self.by]
    }
}

pub fn middle([l, t, r, b]: Edges) -> P {
    [(l + r) * 0.5, (t + b) * 0.5]
}

// The outlines of a thing where it stands. Its own path is stretched over its box.
pub fn outlines(t: &Thing, e: Edges) -> Vec<Vec<P>> {
    let own = read(&t.d).ok().filter(|_| !t.d.is_empty());
    if let Some((own, [l, u, r, d])) = own.and_then(|o| o.bounds().map(|b| (o, b))) {
        let k = [
            (e[2] - e[0]) / (r - l).max(1e-3),
            (e[3] - e[1]) / (d - u).max(1e-3),
        ];
        let fine = 0.4 / k[0].max(k[1]).max(1e-3);
        let put = |p: P| [e[0] + (p[0] - l) * k[0], e[1] + (p[1] - u) * k[1]];
        let all = own.flat(fine).into_iter();
        return all.map(|c| c.into_iter().map(put).collect()).collect();
    }
    vec![match t.round || t.of == Of::Light {
        true => oval(e),
        false => frame(e),
    }]
}

fn part([l, t, r, b]: Edges, x: f32, y: f32) -> P {
    [l + (r - l) * x, t + (b - t) * y]
}

fn label(paper: &mut Paper, e: Edges, text: &str) {
    let [l, t, r, b] = paper.inside;
    let seen = [e[0].max(l), e[1].max(t), e[2].min(r), e[3].min(b)];
    if seen[0] >= seen[2] || seen[1] >= seen[3] {
        return;
    }
    let lines = super::pencil::wrapped(text, LABEL_PX, (seen[2] - seen[0] - 10.0).max(80.0), 2);
    let high = LABEL_PX * 1.25;
    let wide = lines.iter().map(|s| super::pencil::width(s, LABEL_PX));
    let wide = wide.fold(0.0, f32::max);
    let x = (seen[0] + 5.0).min(r - wide - 6.0).max(l + 2.0);
    let y = (seen[1] + 4.0)
        .min(b - high * lines.len() as f32 - 4.0)
        .max(t + 2.0);
    let back = [
        x - 3.0,
        y,
        x + wide + 3.0,
        y + high * lines.len() as f32 + 2.0,
    ];
    paper.fill(&frame(back), PAPER, 0.86);
    for (i, s) in lines.iter().enumerate() {
        paper.note([x, y + high * (i as f32 + 0.86)], LABEL_PX, s, LEAD);
    }
}

pub fn draw(paper: &mut Paper, t: &Thing, spot: &Spot, seed: f32) {
    let e = spot.edges(t.at);
    let (wide, much) = match t.deep {
        Deep::Back => (1.3, 0.45),
        Deep::Middle => (2.0, 0.75),
        Deep::Front => (3.2, 1.0),
    };
    let lead = Pencil {
        tone: LEAD,
        wide,
        much,
        loose: 0.9,
    };
    let thin = Pencil {
        wide: 1.1,
        much: much * 0.5,
        ..lead
    };
    if t.of == Of::Letters {
        return paper.letters(e, &t.say, LEAD, much);
    }
    let all = outlines(t, e);
    let grey = match t.of {
        Of::Photo | Of::Footage => 0.20,
        Of::Body => 0.30,
        Of::Interface | Of::Shape => 0.10,
        _ => 0.0,
    };
    for o in all.iter().filter(|_| grey > 0.0 && t.of != Of::Line) {
        paper.fill(o, PAPER, 1.0);
        paper.fill(o, LEAD, grey * much);
    }
    let mut also = |points: &[P]| paper.line(points, &thin, seed + points[0][0]);
    let at = |x: f32, y: f32| part(e, x, y);
    match t.of {
        Of::Photo => {
            also(&[at(0.0, 0.0), at(1.0, 1.0)]);
            also(&[at(1.0, 0.0), at(0.0, 1.0)]);
        }
        Of::Footage => also(&[
            at(0.42, 0.36),
            at(0.62, 0.5),
            at(0.42, 0.64),
            at(0.42, 0.36),
        ]),
        Of::Interface => {
            also(&[at(0.0, 0.14), at(1.0, 0.14)]);
            for y in [0.36, 0.56, 0.76] {
                also(&[at(0.08, y), at(0.72, y)]);
            }
        }
        Of::Data => {
            for i in 0..12 {
                let x = (i as f32 + 0.5) / 12.0;
                let high = 0.25 + 0.65 * (0.5 + 0.5 * (i as f32 * 1.7 + seed).sin());
                also(&[at(x, 1.0), at(x, 1.0 - high)]);
            }
        }
        // The side that lies in the shade.
        Of::Body if t.d.is_empty() => {
            for i in 1..7 {
                let y = i as f32 / 7.0;
                also(&[at(0.62, y), at(0.97, (y - 0.1).max(0.02))]);
            }
        }
        Of::Light => {
            for k in [0.66f32, 0.36] {
                let (a, b) = (
                    at(0.5 - k * 0.5, 0.5 - k * 0.5),
                    at(0.5 + k * 0.5, 0.5 + k * 0.5),
                );
                also(&oval([a[0], a[1], b[0], b[1]]));
            }
        }
        _ => {}
    }
    for (i, o) in all.iter().enumerate() {
        paper.line(o, &lead, seed + i as f32);
        // A hand goes over it twice.
        paper.line(o, &Pencil { loose: 1.8, ..thin }, seed * 1.7 + 3.0);
    }
    label(paper, e, &t.say);
}
