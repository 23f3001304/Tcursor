use super::super::live::Live;
use super::super::places::{frame, Frame};
use super::moved::Moved;
use crate::edit::art::part::kinds::{Kind, Lay, Many, MAX_COPIES};
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::filled;
use crate::edit::art::row::Row;
use std::f32::consts::TAU;

// How long bars grow and numbers count when nothing else is said.
pub const GROWS: f32 = 1.4;

// Whether a part leaves at the end, or stays because the next drawing goes on with it, or with something inside it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stays {
    #[default]
    Leaves,
    Within,
    Whole,
}

// The way in and out that a part takes over from the group around it, and how much later it is than the others.
#[derive(Clone, Copy, Default)]
pub struct Over<'a> {
    pub come: Option<&'a Move>,
    pub go: Option<&'a Move>,
    pub late: f32,
    pub soon: f32,
    // When the group around it set off, in seconds.
    pub since: f32,
    pub stays: Stays,
    // Somebody else takes it from place to place.
    pub led: bool,
}

fn step(m: Option<&Move>) -> f32 {
    m.map_or(0.0, |m| m.each)
}

// The parts of a list one after another, each with what it takes over.
pub fn queue<'a>(parts: &'a [Part], over: Over<'a>) -> impl Iterator<Item = (&'a Part, Over<'a>)> {
    let last = parts.len().saturating_sub(1) as f32;
    parts.iter().enumerate().map(move |(i, p)| {
        let own = Over {
            late: over.late + step(over.come) * i as f32,
            soon: over.soon + step(over.go) * (last - i as f32),
            ..over
        };
        (p, own)
    })
}

// Where copy `i` stands, seen from the first one.
pub fn laid(m: &Many, i: usize, n: usize, [_, _, w, h]: Frame) -> [f32; 2] {
    let (at, side) = (i as f32, [w + m.gap, h + m.gap]);
    match m.lay {
        Lay::Across => [at * side[0], 0.0],
        Lay::Down => [0.0, at * side[1]],
        Lay::Grid => {
            let row = m.across.max(1) as usize;
            [(i % row) as f32 * side[0], (i / row) as f32 * side[1]]
        }
        Lay::Ring => {
            let (s, c) = (at / n.max(1) as f32 * TAU).sin_cos();
            [s * m.far, -c * m.far]
        }
        Lay::Still => [0.0; 2],
    }
}

// The row of every copy, one after the other. Without rows there are as many without one.
pub fn rowed<'a>(m: &'a Many, rows: &'a [Row]) -> impl Iterator<Item = Option<&'a Row>> + 'a {
    let bare = if rows.is_empty() { m.n as usize } else { 0 };
    let own = rows
        .iter()
        .flat_map(|r| std::iter::repeat_n(Some(r), m.each(r)));
    own.chain(std::iter::repeat_n(None, bare))
}

// Every copy of a part: what it knows, what it takes over, and how far from the first one it stands.
pub fn copies<'a>(
    p: &'a Part,
    l: &Live<'a>,
    over: Over<'a>,
    mut each: impl FnMut(&Live<'a>, Over<'a>, [f32; 2]),
) {
    let l = &l.reads(p);
    let Some(m) = &p.many else {
        return each(l, over, [0.0; 2]);
    };
    let rows: &'a [Row] = match m.data.is_empty() {
        true => &[],
        false => l.art.table(&m.data),
    };
    let n = m.count(rows).min(MAX_COPIES as usize);
    let mut all = l.over(p, rows);
    if !m.tone.is_empty() {
        all.bare = &m.tone;
    }
    for (i, row) in rowed(m, rows).take(n).enumerate() {
        let own = all.copy(i, row, n);
        let (come, go) = (p.come.as_ref().or(over.come), p.go.as_ref().or(over.go));
        let late = Over {
            late: over.late + step(come) * i as f32,
            soon: over.soon + step(go) * (n - 1 - i) as f32,
            ..over
        };
        each(&own, late, laid(m, i, n, frame(p, &own)));
    }
}

// Whether a part has a line that can be drawn bit by bit. Everything else that is to be drawn fades in.
pub fn lined(p: &Part) -> bool {
    match p.kind {
        Kind::Line | Kind::Link => true,
        Kind::Icon => !filled(&p.icon),
        Kind::Box | Kind::Oval | Kind::Path => !p.line.is_empty(),
        _ => false,
    }
}

// How far a part has come at this moment, what its values know of that, and what its own parts take over.
pub struct Due<'a> {
    pub moved: Moved,
    pub live: Live<'a>,
    pub inner: Over<'a>,
}

pub fn due<'a>(p: &'a Part, l: &Live<'a>, over: Over<'a>) -> Due<'a> {
    // A group whose parts follow one another hands its way in on to them, and a text does so to its words.
    let steps = |m: &Move| match p.kind {
        _ if m.how == How::Carry => false,
        Kind::Group | Kind::Stage => true,
        Kind::Words => !matches!(m.how, How::Draw | How::Type | How::None),
        _ => false,
    };
    let hands = |m: &Option<Move>| {
        let m = m.as_ref().filter(|_| p.many.is_none());
        m.is_some_and(|m| m.each > 0.0 && steps(m))
    };
    let (gives, takes) = (hands(&p.come), hands(&p.go));
    let come = p.come.as_ref().or(over.come).filter(|_| !gives);
    let leaves = p.go.as_ref().or(over.go);
    let go = leaves.filter(|_| !takes && over.stays == Stays::Leaves);
    // What it says itself counts from its own time, late or not.
    let mut moved = Moved::of(come, go, l, over.late, over.soon);
    if over.led {
        moved.led();
    }
    let said = p.come.as_ref().or(over.come);
    let since = said.map_or(over.since, |m| m.at.secs + over.late);
    let grown = |moved: &Moved, t: f32| match come.map(|m| m.how) {
        Some(How::Draw) => moved.even,
        // What goes on has grown already.
        Some(How::Carry) => 1.0,
        _ => ((t - since) / GROWS).clamp(0.0, 1.0),
    };
    let mid = Live {
        t: l.t - l.aside,
        ..*l
    };
    let there = Moved::of(come, go, &mid, over.late, over.soon);
    let live = Live {
        p: moved.p,
        grown: grown(&moved, l.t),
        midst: [there.p, grown(&there, mid.t)],
        ..*l
    };
    let inner = Over {
        come: p.come.as_ref().filter(|_| gives),
        // The others in the group of a part that stays leave by themselves.
        go: match over.stays {
            Stays::Leaves => p.go.as_ref().filter(|_| takes),
            Stays::Within => leaves,
            Stays::Whole => None,
        },
        since,
        stays: Stays::Leaves,
        led: false,
        ..over
    };
    Due { moved, live, inner }
}
