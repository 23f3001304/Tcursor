use crate::actions::model::ActionKind;
use crate::ai::context::take::{sh, Take};
use crate::ai::plan::ops::space::free;
use crate::ai::plan::transcript::region;
use crate::events::track::cursortype::CursorType;
use crate::export::pipeline::silence::intersect;

pub const STILL_MS: u32 = 2_000;
pub const QUIET_MS: u32 = 1_500;
pub const SAID_MAX: usize = 140;
const BURST_GAP_MS: u32 = 1_000;
const SAID_GAP_MS: u32 = 800;
const MIN_FIELD_MS: u32 = 300;

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Clicks(Vec<(f32, f32, &'static str)>),
    Layout(String),
    Typing(u32),
    Quiet(u32),
    Idle(u32),
    Field,
    Said(String),
    // The screen changes without a click: what and where, in words.
    Stir(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub from: u32,
    pub to: u32,
    pub what: What,
}

impl Moment {
    pub fn new(from: u32, to: u32, what: What) -> Self {
        Self { from, to, what }
    }
}

pub fn collect(take: &Take) -> Vec<Moment> {
    let (screen, shift) = (&take.log.screen, take.shift);
    let mut m: Vec<Moment> = take
        .clicks()
        .iter()
        .map(|c| {
            let (x, y) = (c.x * screen.w as f32, c.y * screen.h as f32);
            let place = region(x as i32, y as i32, screen.w, screen.h);
            Moment::new(c.t_ms, c.t_ms, What::Clicks(vec![(c.x, c.y, place)]))
        })
        .collect();
    for a in &take.actions {
        if let ActionKind::SetLayout(id) = a.kind {
            let name = serde_json::to_value(id)
                .ok()
                .and_then(|v| v.as_str().map(String::from))
                .unwrap_or_default();
            let t = sh(a.t, shift);
            m.push(Moment::new(t, t, What::Layout(name)));
        }
    }
    let bursts = typing_bursts(take);
    m.extend(
        bursts
            .iter()
            .map(|&(s, e)| Moment::new(s, e, What::Typing(1))),
    );
    let (quiet, idle) = still(take);
    m.extend(
        quiet
            .iter()
            .map(|&(s, e)| Moment::new(s, e, What::Quiet(1))),
    );
    m.extend(idle.iter().map(|&(s, e)| Moment::new(s, e, What::Idle(1))));
    m.extend(fields(take));
    m.extend(said(take));
    m.sort_by_key(|x| x.from);
    m
}

fn typing_bursts(take: &Take) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32, u32)> = Vec::new();
    for t in take.typing.iter().map(|&t| sh(t, take.shift)) {
        match out.last_mut() {
            Some(b) if t.saturating_sub(b.1) < BURST_GAP_MS => {
                b.1 = b.1.max(t);
                b.2 += 1;
            }
            _ => out.push((t, t, 1)),
        }
    }
    out.retain(|b| b.2 > 1);
    out.into_iter().map(|(s, e, _)| (s, e)).collect()
}

fn still(take: &Take) -> (Vec<(u32, u32)>, Vec<(u32, u32)>) {
    let mut busy: Vec<u32> = take
        .log
        .events
        .iter()
        .map(|e| e.t)
        .chain(take.typing.iter().copied())
        .map(|t| sh(t, take.shift).min(take.dur_ms))
        .chain([0, take.dur_ms])
        .collect();
    busy.sort_unstable();
    let still: Vec<(u32, u32)> = busy
        .windows(2)
        .map(|w| (w[0], w[1]))
        .filter(|(s, e)| e - s >= STILL_MS)
        .collect();
    let silent = match &take.silence {
        Some(s) => intersect(&still, s),
        None => still.clone(),
    };
    let talk = talking(take);
    let quiet = without(&silent, &talk, QUIET_MS);
    let idle = without(&still, &quiet, STILL_MS);
    (quiet, idle)
}

fn without(spans: &[(u32, u32)], taken: &[(u32, u32)], min: u32) -> Vec<(u32, u32)> {
    spans
        .iter()
        .flat_map(|&(s, e)| free(s, e, taken))
        .filter(|(s, e)| e - s >= min)
        .collect()
}

fn talking(take: &Take) -> Vec<(u32, u32)> {
    take.doc
        .captions
        .iter()
        .flat_map(|c| {
            if c.words.is_empty() {
                vec![(c.start_ms, c.end_ms)]
            } else {
                c.words.iter().map(|w| (w.start_ms, w.end_ms)).collect()
            }
        })
        .collect()
}

fn fields(take: &Take) -> Vec<Moment> {
    let (mut out, mut open) = (Vec::new(), None::<u32>);
    let changes = take
        .cursor
        .samples
        .iter()
        .map(|&(t, ct)| (sh(t, take.shift), ct));
    for (t, ct) in changes.chain([(take.dur_ms, CursorType::Arrow)]) {
        if ct == CursorType::IBeam {
            open.get_or_insert(t);
        } else if let Some(start) = open.take() {
            if t.saturating_sub(start) >= MIN_FIELD_MS {
                out.push(Moment::new(start, t, What::Field));
            }
        }
    }
    out
}

fn said(take: &Take) -> Vec<Moment> {
    let mut out: Vec<Moment> = Vec::new();
    for c in &take.doc.captions {
        let text = c.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            continue;
        }
        if let Some(Moment {
            to,
            what: What::Said(line),
            ..
        }) = out.last_mut()
        {
            let room = line.chars().count() + text.chars().count() < SAID_MAX;
            if room && c.start_ms.saturating_sub(*to) <= SAID_GAP_MS {
                *line = format!("{line} {text}");
                *to = c.end_ms;
                continue;
            }
        }
        out.push(Moment::new(
            c.start_ms,
            c.end_ms,
            What::Said(clip_text(&text, SAID_MAX)),
        ));
    }
    out
}

pub fn clip_text(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let head: String = s.chars().take(max).collect();
    let cut = head.rfind(' ').unwrap_or(head.len());
    format!("{}...", head[..cut].trim_end())
}

#[cfg(test)]
#[path = "moments_tests.rs"]
mod tests;
