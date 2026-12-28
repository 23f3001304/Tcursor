use crate::edit::art::num::{Num, FAR};
use crate::edit::art::part::kinds::MAX_COPIES;
use crate::edit::art::part::Part;
use crate::edit::art::row::MAX_ROWS;
use crate::edit::art::{view, Art, MAX_SAY, SIDES};
use std::collections::HashSet;

pub const MAX_TEXT: usize = 400;
const MAX_POINTS: usize = 400;

fn short(s: &mut String, most: usize) {
    if s.chars().count() > most {
        *s = s.chars().take(most).collect();
    }
}

fn tidy_part(p: &mut Part, taken: &mut HashSet<String>) {
    if p.id.trim().is_empty() {
        let kind = serde_json::to_value(p.kind).unwrap_or_default();
        let kind = kind.as_str().unwrap_or("part").to_string();
        let mut nth = 1;
        while taken.contains(&format!("{kind}{nth}")) {
            nth += 1;
        }
        p.id = format!("{kind}{nth}");
        taken.insert(p.id.clone());
    }
    for (_, n, lo, hi) in p.numbers() {
        n.tidy(lo, hi);
    }
    for v in [&mut p.shade, &mut p.glow] {
        *v = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
    p.shown.tidy();
    p.letters.tidy();
    for m in [&mut p.come, &mut p.go].into_iter().flatten() {
        m.tidy();
    }
    if let Some(m) = &mut p.many {
        m.n = m.n.clamp(1, MAX_COPIES);
        m.across = m.across.clamp(1, 100);
        m.units = if m.units.is_finite() {
            m.units.max(0.0)
        } else {
            0.0
        };
    }
    p.about = p.about.filter(|a| a.iter().all(|v| v.is_finite()));
    p.dash = p
        .dash
        .filter(|d| d.iter().all(|v| v.is_finite() && *v > 0.0));
    short(&mut p.text, MAX_TEXT);
    p.points.truncate(MAX_POINTS);
    let whole = |n: &Num| n.fixed().is_none_or(f32::is_finite);
    p.points.retain(|p| p.0.iter().all(whole));
    if let Some(e) = &mut p.solid.eye {
        e.tidy();
    }
    p.parts.iter_mut().for_each(|p| tidy_part(p, taken));
}

pub fn tidy(art: &mut Art) {
    short(&mut art.say, MAX_SAY);
    let within = |v: f32| {
        if v.is_finite() {
            v.clamp(SIDES.0, SIDES.1)
        } else {
            1000.0
        }
    };
    art.size = art.size.map(within);
    for rows in art.data.values_mut() {
        rows.truncate(MAX_ROWS);
        rows.iter_mut().for_each(|r| r.tidy());
    }
    for n in art.beats.values_mut() {
        n.tidy(-FAR, FAR);
    }
    let mut taken: HashSet<String> = art.all().iter().map(|p| p.id.clone()).collect();
    art.parts.iter_mut().for_each(|p| tidy_part(p, &mut taken));
    for m in [&mut art.come, &mut art.go].into_iter().flatten() {
        m.tidy();
    }
    view::tidy(&mut art.view);
    art.blur = art
        .blur
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0));
    let b = &mut art.behind;
    let light = b.light.as_mut();
    for v in [&mut b.dark, &mut b.soft, &mut b.back, &mut b.much]
        .into_iter()
        .chain(light)
    {
        *v = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
}
