use crate::edit::art::part::chart::{Mark, Plot};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::draw::line::{strokes, Stroke};
use crate::export::looks::ink::art::draw::words::{face, font, number, wide, write, Line};
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::places::Frame;
use crate::export::looks::ink::pen::paint::{on, Paint, Rgb};
use crate::export::looks::ink::pen::Pen;
use std::borrow::Cow;

// The colours of several things in one chart, always in this order. What comes after them is grey.
const SERIES: [&str; 5] = ["accent", "second", "third", "fourth", "rest"];
// How much of the time the last bar waits for the first one.
const SPREAD: f32 = 0.6;
// The room between two fields that touch.
pub const GAP: f32 = 3.0;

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

fn needed(v: f32) -> usize {
    let off = |k: f32| ((v * k) - (v * k).round()).abs() > 0.02;
    match v.abs() {
        a if a >= 1000.0 || !off(1.0) => 0,
        _ if !off(10.0) => 1,
        _ => 2,
    }
}

// 1, 2 or 5 with some zeros: a step so that a scale has about so many of them.
pub fn step(far: f32, about: f32) -> f32 {
    let raw = (far / about).max(1e-9);
    let ten = 10f32.powf(raw.log10().floor());
    let k = raw / ten;
    let own = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .find(|s| *s >= k * 0.99);
    own.unwrap_or(10.0) * ten
}

// The most lines that a scale ever has.
const RUNGS: usize = 24;

// The numbers of a scale: all multiples of `by` from `lo` to `hi`.
pub fn rungs(lo: f32, hi: f32, by: f32) -> impl Iterator<Item = f32> {
    let first = (lo / by).ceil();
    let all = (0..RUNGS).map(move |i| (first + i as f32) * by);
    all.take_while(move |v| *v <= hi + by * 0.01)
}

// The upper end of a scale, always so far above the lower one that a number can lie between them.
pub fn above(lo: f32, hi: f32) -> f32 {
    hi.max(lo + (lo.abs() * 1e-4).max(1e-6))
}

impl<'a> Sheet<'a> {
    pub fn of(p: &'a Part, plot: &'a Plot, l: &'a Live<'a>, at: Frame) -> Sheet<'a> {
        let mut rows: Vec<&Row> = l.art.table(&plot.data).iter().collect();
        if plot.sort {
            rows.sort_by(|a, b| b.value.total_cmp(&a.value));
        }
        let all = rows.iter().flat_map(|r| (0..r.columns()).map(|c| r.at(c)));
        let digits = plot.digits.map(|d| d as usize);
        let digits = digits.unwrap_or_else(|| all.map(needed).max().unwrap_or(0));
        let usual = (at[2] * 0.034).min(at[3] * 0.085).clamp(16.0, 44.0);
        Sheet {
            size: l.or(&p.size, usual).max(1.0),
            ink: l.ink("ink"),
            quiet: l.ink("quiet"),
            hair: l.ink("line"),
            font: font(l, &p.font),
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
            weight: 600,
            wide: None,
        }
    }

    pub fn put(&self, pen: &mut Pen, w: Label) {
        if w.alpha <= 0.0 {
            return;
        }
        let line = Line {
            text: &w.text,
            style: face(self.font, w.weight, w.size),
            size: w.size,
            side: w.side,
            wide: w.wide,
            high: w.wide.map(|_| w.size * 2.6),
        };
        write(pen, &line, w.at, Paint::from(w.tone).thin(w.alpha), 0.0);
    }

    pub fn wide(&self, text: &str, size: f32) -> f32 {
        wide(text, face(self.font, 650, size), size)
    }

    // The room the longest name needs, but no more than this part of the chart.
    pub fn names(&self, most: f32) -> f32 {
        if !self.plot.names || self.rows.iter().all(|r| r.name.is_empty()) {
            return 0.0;
        }
        let all = self.rows.iter().map(|r| self.wide(&r.name, self.size));
        all.fold(0.0, f32::max).min(self.at[2] * most)
    }

    // A bar that stands square on its ground and is a little round at the other end. `side` is 0 for one that
    // grows to the right, then down, left and up.
    pub fn bar(&self, pen: &mut Pen, on: [f32; 4], side: usize, c: Paint) {
        let thick = if side % 2 == 0 {
            on[3] - on[1]
        } else {
            on[2] - on[0]
        };
        let round = (thick * 0.2).min(12.0);
        let mut far = on;
        match side {
            0 => far[0] -= round * 2.0,
            1 => far[1] -= round * 2.0,
            2 => far[2] += round * 2.0,
            _ => far[3] += round * 2.0,
        }
        pen.apart(|pen| match pen.also(on, 0.0) {
            true => pen.fill(far, round, c),
            false => pen.fill(on, 0.0, c),
        });
    }

    pub fn hairline(&self, pen: &mut Pen, a: P2, b: P2) {
        pen.line(
            &[a, b],
            1.6,
            Paint::from(self.hair).thin(self.l.grown.min(0.25) * 4.0),
        );
    }

    // A dashed line with its name, such as an average. The words stand at `at`.
    pub fn mark(&self, pen: &mut Pen, m: &Mark, line: [P2; 2], at: P2, side: Side) {
        let seen = ((self.l.grown - 0.5) * 2.0).clamp(0.0, 1.0);
        let s = Stroke {
            wide: 2.4,
            dash: Some([10.0, 8.0]),
            draw: seen,
            tips: Default::default(),
            paint: self.quiet.into(),
        };
        strokes(pen, &[line.to_vec()], &s);
        let text = format!("{} {}", m.name, self.say(m.value));
        let own = Label {
            size: self.size * 0.82,
            tone: self.quiet,
            alpha: seen,
            ..self.label(text.trim(), at, side)
        };
        self.put(pen, own);
    }

    // Words that lie on a field of this colour.
    pub fn upon(&self, c: Rgb) -> Rgb {
        on(c)
    }
}
