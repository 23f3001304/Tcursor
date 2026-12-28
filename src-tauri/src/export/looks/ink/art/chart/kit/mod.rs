mod steps;

use crate::edit::art::part::chart::{Mark, Plot};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::{mix, P2};
use crate::export::looks::ink::art::draw::line::{strokes, Stroke};
use crate::export::looks::ink::art::draw::words::{face, font, number, wide, write, Line};
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::places::Frame;
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{on, Paint, Rgb};
use crate::export::looks::ink::pen::Pen;
use std::borrow::Cow;
use steps::needed;
pub use steps::{above, rungs, step};

// The colours of several things in one chart, always in this order. What comes after them is grey.
const SERIES: [&str; 5] = ["accent", "second", "third", "fourth", "rest"];
// How much of the time the last bar waits for the first one.
const SPREAD: f32 = 0.6;
// The room between two fields that touch.
pub const GAP: f32 = 3.0;
// The small print beside the size of the letters: periods, the numbers of a scale, what a number is about.
pub const SMALL: f32 = 0.7;
// How much of its colour a bar has where it begins.
const NEAR: f32 = 0.86;

pub struct Sheet<'a> {
    pub l: &'a Live<'a>,
    pub plot: &'a Plot,
    pub rows: Vec<&'a Row>,
    pub at: Frame,
    pub size: f32,
    pub ink: Rgb,
    pub quiet: Rgb,
    pub hair: Rgb,
    pub digits: usize,
    pub font: &'a str,
}

// Some words of a chart: where the left, the middle or the right of them stands, and the middle of their height.
pub struct Label<'a> {
    pub text: Cow<'a, str>,
    pub at: P2,
    pub side: Side,
    pub size: f32,
    pub tone: Rgb,
    pub alpha: f32,
    pub weight: u16,
    pub wide: Option<f32>,
}

// Book, poster and written letters have figures of uneven height or none that one can read when small. Where nobody
// asked for them in the chart itself it takes plain ones.
fn sober(font: &str, may: bool) -> &str {
    match font {
        "classic" | "italic" | "hand" | "poster" if may => "rounded",
        own => own,
    }
}

impl<'a> Sheet<'a> {
    pub fn of(p: &'a Part, plot: &'a Plot, l: &'a Live<'a>, at: Frame) -> Sheet<'a> {
        let mut rows: Vec<&Row> = l.art.table(&plot.data).iter().collect();
        if plot.sort {
            rows.sort_by(|a, b| b.value.total_cmp(&a.value));
        }
        let all = rows.iter().flat_map(|r| (0..r.columns()).map(|c| r.at(c)));
        let digits = match plot.digits {
            _ if all.clone().all(|v| v.fract() == 0.0) => 0,
            Some(d) => d as usize,
            None => all.map(needed).max().unwrap_or(0),
        };
        let usual = (at[2] * 0.034).min(at[3] * 0.085).clamp(16.0, 44.0);
        Sheet {
            size: l.or(&p.size, usual).max(1.0),
            ink: l.ink("ink"),
            quiet: l.ink("quiet"),
            hair: l.ink("line"),
            font: sober(font(l, &p.font), p.font.is_empty()),
            digits: digits.min(6),
            l,
            plot,
            rows,
            at,
        }
    }

    // A number as it is written in this chart.
    pub fn say(&self, v: f32) -> String {
        let p = self.plot;
        format!("{}{}{}", p.before, number(v, self.digits), p.after)
    }

    // The same for a scale that goes on in steps of `by`.
    pub fn rung(&self, v: f32, by: f32) -> String {
        let p = self.plot;
        format!(
            "{}{}{}",
            p.before,
            number(v, needed(by).min(self.digits)),
            p.after
        )
    }

    // How far the thing at this place has grown, from 0 to 1. The first ones set off first.
    pub fn grown(&self, i: usize, n: usize) -> f32 {
        let late = i as f32 / n.saturating_sub(1).max(1) as f32 * SPREAD;
        let q = (self.l.grown * (1.0 + SPREAD) - late).clamp(0.0, 1.0);
        1.0 - (1.0 - q).powi(3)
    }

    // The biggest number of the first column, or what the scale is said to go to.
    pub fn most(&self) -> f32 {
        let own = self.rows.iter().map(|r| r.value);
        let mark = self.plot.mark.as_ref().map(|m| m.value);
        let far = own.chain(mark).fold(0.0, f32::max);
        self.plot.most.unwrap_or(far).max(1e-6)
    }

    pub fn is_focus(&self, r: &Row) -> bool {
        self.plot.focus.iter().any(|f| *f == r.name)
    }

    pub fn focused(&self) -> bool {
        self.rows.iter().any(|r| self.is_focus(r))
    }

    // The colour of a row that stands beside others of its kind: all alike, but for those it is about.
    pub fn tone(&self, r: &Row) -> Rgb {
        match () {
            _ if !r.tone.is_empty() => self.l.ink(&r.tone),
            _ if self.focused() && !self.is_focus(r) => self.l.ink("rest"),
            _ => self.l.ink("accent"),
        }
    }

    // The colour of a row or a column that is something of its own.
    pub fn series(&self, i: usize) -> Rgb {
        self.l.ink(SERIES[i.min(SERIES.len() - 1)])
    }

    pub fn own(&self, i: usize) -> Rgb {
        let r = self.rows[i];
        match r.tone.is_empty() && !self.focused() {
            true => self.series(i),
            false => self.tone(r),
        }
    }

    // How strong the words of a row are: those it is about are darkest.
    pub fn word(&self, r: &Row) -> Rgb {
        if self.focused() && !self.is_focus(r) {
            self.quiet
        } else {
            self.ink
        }
    }

    pub fn label<'b>(&self, text: impl Into<Cow<'b, str>>, at: P2, side: Side) -> Label<'b> {
        Label {
            text: text.into(),
            at,
            side,
            size: self.size,
            tone: self.ink,
            alpha: 1.0,
            weight: 580,
            wide: None,
        }
    }

    // The same in small print, which is there from the start.
    pub fn small<'b>(&self, text: impl Into<Cow<'b, str>>, at: P2, side: Side) -> Label<'b> {
        Label {
            size: self.size * SMALL,
            tone: self.quiet,
            weight: 480,
            alpha: (self.l.grown * 4.0).min(1.0),
            ..self.label(text, at, side)
        }
    }

    // All figures of a chart are as wide as each other, or they would shake while they count.
    fn face(&self, weight: u16, size: f32) -> Style {
        Style {
            even: true,
            ..face(self.font, weight, size)
        }
    }

    pub fn put(&self, pen: &mut Pen, w: Label) {
        if w.alpha <= 0.0 {
            return;
        }
        let line = Line {
            text: &w.text,
            style: self.face(w.weight, w.size),
            size: w.size,
            side: w.side,
            wide: w.wide,
            high: w.wide.map(|_| w.size * 2.6),
        };
        write(pen, &line, w.at, Paint::from(w.tone).thin(w.alpha), 0.0);
    }

    pub fn wide(&self, text: &str, size: f32) -> f32 {
        wide(text, self.face(620, size), size)
    }

    // The room the longest name needs, but no more than this part of the chart.
    pub fn names(&self, most: f32) -> f32 {
        if !self.plot.names || self.rows.iter().all(|r| r.name.is_empty()) {
            return 0.0;
        }
        let all = self.rows.iter().map(|r| self.wide(&r.name, self.size));
        all.fold(0.0, f32::max).min(self.at[2] * most)
    }

    // A bar with square ends that gets a little stronger on its way. `side` is where it grows to: 0 is right, then
    // down, left and up.
    pub fn bar(&self, pen: &mut Pen, on: [f32; 4], side: usize, c: Rgb) {
        let [l, t, r, b] = on;
        let (from, to) = match side {
            0 => ([l, t], [r, t]),
            1 => ([l, t], [l, b]),
            2 => ([r, t], [l, t]),
            _ => ([l, b], [l, t]),
        };
        let ground = self.l.ink("ground");
        let near = [0, 1, 2].map(|i| mix(ground[i], c[i], NEAR));
        pen.fill(on, 0.0, Paint::two((near, 1.0), (c, 1.0), from, to));
    }

    pub fn hairline(&self, pen: &mut Pen, a: P2, b: P2) {
        self.rule(pen, a, b, self.hair, 1.4);
    }

    // The line that things stand on.
    pub fn ground(&self, pen: &mut Pen, a: P2, b: P2) {
        self.rule(pen, a, b, self.quiet, 2.0);
    }

    fn rule(&self, pen: &mut Pen, a: P2, b: P2, c: Rgb, wide: f32) {
        let seen = self.l.grown.min(0.25) * 4.0;
        pen.line(&[a, b], wide, Paint::from(c).thin(seen));
    }

    // A dashed line with its name, such as an average. The words stand at `at`.
    pub fn mark(&self, pen: &mut Pen, m: &Mark, line: [P2; 2], at: P2, side: Side) {
        let seen = ((self.l.grown - 0.5) * 2.0).clamp(0.0, 1.0);
        let s = Stroke {
            wide: 2.0,
            dash: Some([7.0, 6.0]),
            draw: seen,
            tips: Default::default(),
            paint: self.quiet.into(),
        };
        strokes(pen, &[line.to_vec()], &s);
        let text = format!("{} {}", m.name, self.say(m.value));
        let own = Label {
            alpha: seen,
            ..self.small(text.trim(), at, side)
        };
        self.put(pen, own);
    }

    // Words that lie on a field of this colour.
    pub fn upon(&self, c: Rgb) -> Rgb {
        on(c)
    }
}

#[cfg(test)]
#[path = "kit_tests.rs"]
mod tests;
