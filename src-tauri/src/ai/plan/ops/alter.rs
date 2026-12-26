use crate::ai::context::items::{effect_percent, glide_s, Item, ItemKind, Items};
use crate::ai::plan::field::{Field, LAYOUTS};
use crate::ai::plan::mapping::{finite, ms, words, RawEdit, Reading};
use crate::ai::plan::offer::{ALL, EVERYTHING};
use crate::ai::plan::ops::add::{blur_strength, dim, factor, min_ms, wire, Found};
use crate::ai::plan::ops::patch::{self, Patch};
use crate::ai::plan::ops::space::{free, longest, shares_a_row, taken};
use crate::ai::plan::schema::{ASKED_MAX_SCALE, GLIDE_S, MIN_SCALE};
use crate::ai::plan::shape::changeable;
use crate::edit::model::{EditDoc, ZoomTarget};

const SAME_MS: u32 = 60;

pub(crate) fn each(e: RawEdit, items: &Items) -> Vec<RawEdit> {
    let Some(kind) = e.kind.strip_suffix(ALL).map(String::from) else {
        return vec![e];
    };
    let after = e.after.and_then(ms).unwrap_or(0);
    let before = e.before.and_then(ms).filter(|b| *b > 0).unwrap_or(u32::MAX);
    items
        .all()
        .filter(|i| e.what == EVERYTHING || e.what == i.kind.name())
        .filter(|i| i.from + SAME_MS >= after && i.from < before)
        .map(|i| RawEdit {
            kind: kind.clone(),
            id: Some(i.handle.clone()),
            from: None,
            to: None,
            ..e.clone()
        })
        .collect()
}

fn target<'a>(e: &RawEdit, r: &'a Reading) -> Option<&'a Item> {
    r.items.find(e.id.as_deref()?)
}

pub(crate) fn remove(e: &RawEdit, r: &Reading) -> Option<Found> {
    let item = target(e, r)?;
    let op = patch::remove(item.kind, &item.id);
    Some(match item.kind {
        ItemKind::Trim => Found::new(0, 0, vec![op]),
        _ => Found::new(item.from, item.to, vec![op]),
    })
}

pub(crate) fn change(e: &RawEdit, r: &Reading) -> Option<Found> {
    let item = target(e, r).filter(|i| !r.gone.contains(&i.handle.as_str()))?;
    let allowed = |f: Field| changeable(item.kind).contains(&f);
    let (from, to) = if allowed(Field::From) {
        moved(e, item, r).unwrap_or((item.from, item.to))
    } else {
        (item.from, item.to)
    };
    let mut p = Patch {
        start_ms: (from != item.from).then_some(from),
        end_ms: (to != item.to).then_some(to),
        ..Default::default()
    };
    let rect = r.rect(e.rect, from, to).filter(|_| allowed(Field::Rect));
    match item.kind {
        ItemKind::Zoom => {
            p.scale = finite(e.scale).map(|s| s.clamp(MIN_SCALE, ASKED_MAX_SCALE));
            p.target = rect.map(|b| ZoomTarget::Fixed {
                x: b[0] + b[2] / 2.0,
                y: b[1] + b[3] / 2.0,
            });
            p.glide_ms = glide(e, item, r.doc);
        }
        ItemKind::Layout => {
            p.layout = e.layout.clone().filter(|l| LAYOUTS.contains(&l.as_str()));
        }
        ItemKind::Spotlight => p.dim = strength(e, item, r.doc).and(dim(e.strength)),
        ItemKind::Highlight => {
            p.dim = strength(e, item, r.doc).and(dim(e.strength));
            p.rect = rect;
        }
        ItemKind::Mask => {
            p.strength = strength(e, item, r.doc).and(blur_strength(e.strength));
            p.rect = rect;
        }
        ItemKind::Text => {
            p.text = words(e.words.as_deref());
            p.pos = wire(e.place.as_deref());
            p.size = wire(e.size.as_deref());
        }
        ItemKind::Caption => p.text = words(e.words.as_deref()),
        ItemKind::Speed => p.factor = factor(e.factor),
        ItemKind::Cut | ItemKind::Trim => {}
    }
    if p.is_empty() {
        return None;
    }
    let op = p.op(item.kind, &item.id)?;
    let mut after = r.doc.clone();
    crate::edit::ops::api::apply(&mut after, op.clone());
    if after == *r.doc {
        return None;
    }
    let mut found = Found::new(from, to, vec![op]);
    found.rect = rect;
    Some(found)
}

fn moved(e: &RawEdit, item: &Item, r: &Reading) -> Option<(u32, u32)> {
    let settle = |v: Option<f64>, was: u32| {
        let v = v.and_then(ms)?;
        (v.abs_diff(was) > SAME_MS).then_some(v)
    };
    let long = item.to - item.from;
    let (from, to) = match (settle(e.from, item.from), settle(e.to, item.to)) {
        (None, None) => return None,
        (Some(f), None) if f >= item.to => (f, f.saturating_add(long)),
        (f, t) => (f.unwrap_or(item.from), t.unwrap_or(item.to)),
    };
    let to = to.min(r.dur_ms);
    if from >= to {
        return None;
    }
    let min = min_ms(item.kind);
    let row = if shares_a_row(item.kind) {
        let mut others = r.gone.to_vec();
        others.push(&item.handle);
        taken(r.items, item.kind, &others)
    } else {
        Vec::new()
    };
    longest(free(from, to, &row), min)
}

fn glide(e: &RawEdit, item: &Item, doc: &EditDoc) -> Option<(u32, u32)> {
    let z = doc.zooms.iter().find(|z| z.id == item.id)?;
    let want = e.glide.filter(|g| g.is_finite() && *g > 0.0)?;
    let want = want.clamp(GLIDE_S.0, GLIDE_S.1);
    if (want as f32 - glide_s(z)).abs() < 0.01 {
        return None;
    }
    let ratio = z.zoom_out_ms as f64 / z.zoom_in_ms.max(1) as f64;
    let most = GLIDE_S.1 * 1000.0;
    Some((
        (want * 1000.0) as u32,
        (want * 1000.0 * ratio).min(most) as u32,
    ))
}

fn strength(e: &RawEdit, item: &Item, doc: &EditDoc) -> Option<f64> {
    let now = doc.effects.iter().find(|x| x.id == item.id)?;
    let now = effect_percent(now, doc.settings.clickfx.spotlight_dim);
    e.strength.filter(|s| (s - now as f64).abs() >= 1.0)
}

#[cfg(test)]
#[path = "alter_tests.rs"]
mod tests;
