use crate::ai::context::items::ItemKind;
use crate::ai::plan::field::{LAYOUTS, STYLES};
use crate::ai::plan::mapping::{finite, ms, words, RawEdit, Reading};
use crate::ai::plan::ops::patch::Patch;
use crate::ai::plan::ops::space::{free, longest, taken};
use crate::ai::plan::schema::*;
use crate::edit::effect::STRENGTH_RANGE;
use crate::edit::model::{EffectKind, ZoomTarget};
use crate::edit::ops::api::EditOp;
use crate::export::remap::{FACTOR_MAX, FACTOR_MIN};

const PAST_END_MS: u32 = 1_000;
const WHOLE_FRAME: f32 = 0.95;

pub(crate) struct Found {
    pub from: u32,
    pub to: u32,
    pub rect: Option<[f32; 4]>,
    pub ops: Vec<EditOp>,
}

impl Found {
    pub fn new(from: u32, to: u32, ops: Vec<EditOp>) -> Self {
        Self {
            from,
            to,
            rect: None,
            ops,
        }
    }
}

pub(crate) fn add(e: &RawEdit, kind: ProposalKind, r: &Reading) -> Vec<Found> {
    if kind == ProposalKind::Trim {
        return trim(e, r).into_iter().collect();
    }
    let Some((from, to)) = span(kind, e, r) else {
        return Vec::new();
    };
    match kind {
        ProposalKind::Zoom => zoom(e, from, to, r).into_iter().collect(),
        ProposalKind::Layout => layout(e, from, to, r).into_iter().collect(),
        ProposalKind::Cut => gaps(ItemKind::Cut, from, to, r)
            .into_iter()
            .map(|(s, t)| {
                Found::new(
                    s,
                    t,
                    vec![EditOp::AddCuts {
                        spans: vec![(s, t)],
                    }],
                )
            })
            .collect(),
        ProposalKind::Speed => speed(e, from, to, r),
        ProposalKind::Text => text(e, from, to).into_iter().collect(),
        ProposalKind::Spotlight | ProposalKind::Blur | ProposalKind::Highlight => {
            effect(e, kind, from, to, r).into_iter().collect()
        }
        ProposalKind::Trim | ProposalKind::Remove | ProposalKind::Change => Vec::new(),
    }
}

pub(crate) fn min_ms(kind: ItemKind) -> u32 {
    match kind {
        ItemKind::Zoom | ItemKind::Spotlight => 600,
        ItemKind::Layout | ItemKind::Speed => 1_000,
        _ => 300,
    }
}

fn span(kind: ProposalKind, e: &RawEdit, r: &Reading) -> Option<(u32, u32)> {
    let (from, to) = (ms(e.from?)?, ms(e.to?)?);
    if from >= r.dur_ms || to <= from || to > r.dur_ms.saturating_add(PAST_END_MS) {
        return None;
    }
    let to = to.min(r.dur_ms);
    let (lo, most) = match kind {
        ProposalKind::Zoom => (min_ms(ItemKind::Zoom), 6_000),
        ProposalKind::Spotlight | ProposalKind::Highlight => (600, 6_000),
        ProposalKind::Layout | ProposalKind::Speed => (1_000, r.dur_ms),
        ProposalKind::Text => (500, r.dur_ms),
        _ => (300, r.dur_ms),
    };
    let hi = if r.asked { r.dur_ms } else { most };
    let long = (to - from).clamp(lo.min(r.dur_ms), hi.min(r.dur_ms).max(lo.min(r.dur_ms)));
    let to = from.checked_add(long)?;
    (to <= r.dur_ms).then_some((from, to))
}

fn gaps(kind: ItemKind, from: u32, to: u32, r: &Reading) -> Vec<(u32, u32)> {
    free(from, to, &taken(r.items, kind, r.gone))
        .into_iter()
        .filter(|(s, t)| t - s >= min_ms(kind))
        .collect()
}

fn zoom(e: &RawEdit, from: u32, to: u32, r: &Reading) -> Option<Found> {
    let aims = |b: &[f32; 4]| b[2].min(b[3]) < WHOLE_FRAME;
    let rect = r.rect(e.rect, from, to).filter(aims);
    let near = snap_to_click(from, r.clicks);
    let within = if r.asked { PRE_ROLL_MS } else { SNAP_MS };
    let from_click = near
        .filter(|c| c.t_ms.abs_diff(from) <= within)
        .map(|c| c.t_ms.saturating_sub(PRE_ROLL_MS));
    let (start, end) = match from_click {
        Some(t) => (t, (t + (to - from)).min(r.dur_ms)),
        None => (from, to),
    };
    let row = taken(r.items, ItemKind::Zoom, r.gone);
    let (start, end) = longest(free(start, end, &row), min_ms(ItemKind::Zoom))?;
    let most = if r.asked { ASKED_MAX_SCALE } else { MAX_SCALE };
    let by_rect = rect.map(|b| (1.0 / b[2].max(b[3])).clamp(MIN_SCALE, MAX_SCALE));
    let scale = finite(e.scale)
        .map(|s| s.clamp(MIN_SCALE, most))
        .or(by_rect)
        .unwrap_or(2.0);
    let mut ops = vec![EditOp::AddZoomFull {
        at_ms: start,
        dur_ms: end - start,
        scale,
    }];
    let point = rect
        .map(|b| (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0))
        .or_else(|| near.map(|c| (c.x, c.y)));
    if let Some((x, y)) = point {
        let aim = Patch {
            target: Some(ZoomTarget::Fixed { x, y }),
            ..Default::default()
        };
        ops.extend(aim.op(ItemKind::Zoom, NEW_ID));
    }
    let mut found = Found::new(start, end, ops);
    found.rect = rect;
    Some(found)
}

pub(crate) fn snap_to_click(at_ms: u32, clicks: &[ClickAt]) -> Option<ClickAt> {
    clicks
        .iter()
        .min_by_key(|c| c.t_ms.abs_diff(at_ms))
        .filter(|c| c.t_ms.abs_diff(at_ms) <= SNAP_MS)
        .copied()
}

fn layout(e: &RawEdit, from: u32, to: u32, r: &Reading) -> Option<Found> {
    let name = e.layout.as_deref().filter(|l| LAYOUTS.contains(l))?;
    let row = taken(r.items, ItemKind::Layout, r.gone);
    let (from, to) = longest(free(from, to, &row), min_ms(ItemKind::Layout))?;
    let op = EditOp::AddLayoutSeg {
        at_ms: from,
        dur_ms: to - from,
        layout: name.to_string(),
        transition_out_ms: None,
        easing_out: None,
    };
    Some(Found::new(from, to, vec![op]))
}

pub(crate) fn factor(v: Option<f64>) -> Option<f32> {
    finite(v)
        .filter(|f| *f > 0.0 && (f - 1.0).abs() > 0.01)
        .map(|f| f.clamp(FACTOR_MIN as f32, FACTOR_MAX as f32))
}

fn speed(e: &RawEdit, from: u32, to: u32, r: &Reading) -> Vec<Found> {
    let Some(factor) = factor(e.factor) else {
        return Vec::new();
    };
    gaps(ItemKind::Speed, from, to, r)
        .into_iter()
        .map(|(start_ms, end_ms)| {
            let op = EditOp::SetSpeed {
                start_ms,
                end_ms,
                factor,
            };
            Found::new(start_ms, end_ms, vec![op])
        })
        .collect()
}

pub(crate) fn wire<T: serde::de::DeserializeOwned>(v: Option<&str>) -> Option<T> {
    serde_json::from_value(v?.into()).ok()
}

fn text(e: &RawEdit, from: u32, to: u32) -> Option<Found> {
    let style = e.style.as_deref().filter(|s| STYLES.contains(s));
    let said = Patch {
        text: Some(words(e.words.as_deref())?),
        sub: Some(words(e.sub.as_deref())),
        pos: wire(e.place.as_deref()),
        size: wire(e.size.as_deref()),
        ..Default::default()
    };
    let mut ops = vec![EditOp::AddText {
        at_ms: from,
        dur_ms: to - from,
        kind: wire(style).unwrap_or_default(),
        layer: None,
    }];
    ops.extend(said.op(ItemKind::Text, NEW_ID));
    Some(Found::new(from, to, ops))
}

pub(crate) fn blur_strength(percent: Option<f64>) -> Option<f32> {
    let (lo, hi) = STRENGTH_RANGE;
    finite(percent).map(|p| lo + (hi - lo) * (p / 100.0).clamp(0.0, 1.0))
}

pub(crate) fn dim(percent: Option<f64>) -> Option<f32> {
    finite(percent).map(|p| (p / 100.0).clamp(0.2, 0.9))
}

fn effect(e: &RawEdit, kind: ProposalKind, from: u32, to: u32, r: &Reading) -> Option<Found> {
    let rect = r.rect(e.rect, from, to)?;
    let mut patch = Patch::default();
    let (item, made) = match kind {
        ProposalKind::Blur => {
            patch.rect = Some(rect);
            patch.strength = blur_strength(e.strength);
            (ItemKind::Mask, EffectKind::Blur)
        }
        ProposalKind::Highlight => {
            patch.rect = Some(rect);
            patch.dim = dim(e.strength);
            (ItemKind::Highlight, EffectKind::Highlight)
        }
        _ => {
            patch.radius = Some((rect[2].max(rect[3]) / 2.0).clamp(0.05, 0.40));
            (ItemKind::Spotlight, EffectKind::Spotlight)
        }
    };
    let mut ops = vec![EditOp::AddEffect {
        kind: made,
        start_ms: from,
        end_ms: to,
        layer: None,
    }];
    ops.extend(patch.op(item, NEW_ID));
    let mut found = Found::new(from, to, ops);
    found.rect = Some(rect);
    Some(found)
}

fn trim(e: &RawEdit, r: &Reading) -> Option<Found> {
    let from = ms(e.from.unwrap_or(0.0))?;
    let to = match ms(e.to?)? {
        0 => r.dur_ms,
        t => t.min(r.dur_ms),
    };
    let to_end = r.dur_ms - to <= 50;
    if to.saturating_sub(from) < min_ms(ItemKind::Trim) || (from == 0 && to_end) {
        return None;
    }
    let op = EditOp::SetTrim {
        in_ms: from,
        out_ms: if to_end { 0 } else { to },
    };
    Some(Found::new(0, 0, vec![op]))
}

#[cfg(test)]
#[path = "add_tests.rs"]
mod tests;
