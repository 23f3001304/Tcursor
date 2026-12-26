use crate::ai::context::items::Items;
use crate::ai::plan::json::extract_json;
use crate::ai::plan::ops::{add, alter, space};
use crate::ai::plan::schema::*;
use crate::edit::model::EditDoc;
use crate::edit::ops::textops::MAX_TEXT_CHARS;
use serde::Deserialize;

const NOTHING_FITS: &str =
    "The AI suggested something that does not fit this recording. Try saying it another way.";

#[derive(Deserialize)]
struct RawPlan {
    #[serde(default)]
    edits: Vec<serde_json::Value>,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(crate) struct RawEdit {
    pub kind: String,
    pub id: Option<String>,
    pub what: String,
    pub after: Option<f64>,
    pub before: Option<f64>,
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub rect: Option<[f32; 4]>,
    pub scale: Option<f64>,
    pub glide: Option<f64>,
    pub layout: Option<String>,
    pub factor: Option<f64>,
    pub style: Option<String>,
    pub words: Option<String>,
    pub sub: Option<String>,
    pub place: Option<String>,
    pub size: Option<String>,
    pub strength: Option<f64>,
    pub why: String,
}

pub struct Reading<'a> {
    pub dur_ms: u32,
    pub clicks: &'a [ClickAt],
    pub doc: &'a EditDoc,
    pub items: &'a Items,
    pub asked: bool,
    pub sees: bool,
    pub gone: &'a [&'a str],
}

impl Reading<'_> {
    // INVARIANT: a model that saw no picture cannot know where anything is. Its box counts only
    // when it holds a click made while the edit shows, and leaves most of the frame out: a box
    // around everything holds every click.
    pub(crate) fn rect(&self, rect: Option<[f32; 4]>, from: u32, to: u32) -> Option<[f32; 4]> {
        let r = rect.filter(sane_rect)?;
        let around = from.saturating_sub(SNAP_MS)..=to.saturating_add(SNAP_MS);
        let holds = |c: &ClickAt| {
            around.contains(&c.t_ms)
                && (r[0]..=r[0] + r[2]).contains(&c.x)
                && (r[1]..=r[1] + r[3]).contains(&c.y)
        };
        let knows = r[2] * r[3] <= 0.5 && self.clicks.iter().any(holds);
        (self.sees || knows).then_some(r)
    }
}

#[derive(Debug, Default)]
pub struct Plan {
    pub proposals: Vec<AiProposal>,
    pub note: Option<String>,
}

pub fn read_plan(raw: &str, reading: &Reading) -> Option<Plan> {
    let plan: RawPlan = serde_json::from_str(&extract_json(raw)?).ok()?;
    let given = plan.edits.len();
    let edits: Vec<(ProposalKind, RawEdit)> = plan
        .edits
        .into_iter()
        .filter_map(|v| serde_json::from_value::<RawEdit>(v).ok())
        .flat_map(|e| alter::each(e, reading.items))
        .filter_map(|e| ProposalKind::parse(&e.kind).map(|k| (k, e)))
        .filter(|(k, _)| reading.asked || !k.needs_asking())
        .collect();
    let gone: Vec<&str> = edits
        .iter()
        .filter(|(k, _)| *k == ProposalKind::Remove)
        .filter_map(|(_, e)| e.id.as_deref().map(str::trim))
        .collect();
    let r = Reading {
        gone: &gone,
        ..*reading
    };
    let mut out: Vec<AiProposal> = edits
        .iter()
        .flat_map(|(kind, e)| {
            let found = match kind {
                ProposalKind::Remove => alter::remove(e, &r).into_iter().collect(),
                ProposalKind::Change => alter::change(e, &r).into_iter().collect(),
                _ => add::add(e, *kind, &r),
            };
            found.into_iter().map(|f| proposal(*kind, e, f))
        })
        .collect();
    // INVARIANT: removals come first. The space they free is only free once they have run.
    out.sort_by_key(|p| (p.kind != ProposalKind::Remove, p.at_ms));
    out = space::drop_overlaps(out);
    for (i, p) in out.iter_mut().enumerate() {
        p.id = format!("p{i}");
    }
    let note = if out.is_empty() && given > 0 {
        Some(NOTHING_FITS.to_string())
    } else {
        plan.note.map(|n| tidy(&n, NOTE_MAX))
    };
    Some(Plan {
        proposals: out,
        note: note.filter(|n| !n.is_empty()),
    })
}

fn proposal(kind: ProposalKind, e: &RawEdit, f: add::Found) -> AiProposal {
    AiProposal {
        id: String::new(),
        kind,
        why: tidy(&e.why, WHY_MAX),
        at_ms: f.from,
        dur_ms: f.to - f.from,
        rect: f.rect,
        ops: f.ops,
    }
}

pub(crate) fn ms(seconds: f64) -> Option<u32> {
    let ms = (seconds * 1000.0).round();
    (ms >= 0.0 && ms < u32::MAX as f64).then_some(ms as u32)
}

pub(crate) fn finite(v: Option<f64>) -> Option<f32> {
    v.map(|v| v as f32).filter(|v| v.is_finite())
}

pub(crate) fn words(v: Option<&str>) -> Option<String> {
    let lines: Vec<String> = v?
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    let text: String = lines.join("\n").chars().take(MAX_TEXT_CHARS).collect();
    let text = text.trim_end().to_string();
    (!text.is_empty()).then_some(text)
}

pub(crate) fn sane_rect(r: &[f32; 4]) -> bool {
    r.iter().all(|v| v.is_finite())
        && r[2] > 0.02
        && r[3] > 0.02
        && r[0] >= -0.001
        && r[1] >= -0.001
        && r[0] + r[2] <= 1.001
        && r[1] + r[3] <= 1.001
}

fn tidy(line: &str, max: usize) -> String {
    let flat = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let mut out = String::new();
    for w in flat.split(' ') {
        if out.chars().count() + w.chars().count() + 1 > max {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    if out.is_empty() {
        out.extend(flat.chars().take(max));
    }
    out
}

#[cfg(test)]
#[path = "mapping_tests.rs"]
pub(crate) mod tests;
