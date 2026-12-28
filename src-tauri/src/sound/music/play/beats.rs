use super::layers::level;
use super::steps::{beat_of, read};
use super::{Event, Group, What};
use crate::sound::dsp::chance::Chance;
use crate::sound::music::plan::{Part, Way};
use crate::sound::music::style::{Beat, Style};
use crate::sound::music::voice::drums::Drum;

const TAKES: usize = 4;
// Before something louder the deep drum is silent for the last beat, so that its return is felt.
const HOLE: f32 = 1.0;

fn drum(drum: Drum, at: f32, loud: f32, db: f32, pan: f32, take: u32) -> Event {
    Event {
        at,
        group: Group::Drums,
        what: What::Drum(drum),
        loud,
        db,
        pan,
        take,
    }
}

fn effect(kind: &'static str, at: f32, secs: f32, loud: f32, db: f32) -> Event {
    Event {
        at,
        group: Group::Air,
        what: What::Effect(kind, secs),
        loud,
        db,
        pan: 0.0,
        take: 0,
    }
}

fn line(b: &Beat, style: &Style, way: &Way, c: &mut Chance, out: &mut Vec<Event>) {
    for bar in &way.bars {
        if bar.energy < b.from {
            continue;
        }
        let steps = read(b.steps[level(bar.energy)], bar.into);
        for again in 0..(bar.beats / 4.0).ceil() as usize {
            for s in &steps {
                let beat = beat_of(s.at, style.swing) + 4.0 * again as f32;
                let hole = bar.fill && b.drum == Drum::Kick && beat >= bar.beats - HOLE;
                if beat >= bar.beats - 0.01 || hole {
                    continue;
                }
                let loud = (s.loud * c.within(0.92, 1.06)).clamp(0.05, 1.0);
                let take = c.below(TAKES) as u32;
                out.push(drum(b.drum, bar.time(beat), loud, b.db, b.pan, take));
            }
        }
    }
}

// What leads from one stretch into the next one and marks its first beat.
fn changes(style: &Style, way: &Way, out: &mut Vec<Event>) {
    for (i, bar) in way.bars.iter().enumerate() {
        let next = way.bars.get(i + 1);
        let loud = next.map_or(0.7, |n| n.energy);
        if bar.fill {
            if let Some((d, steps)) = style.fill.filter(|_| loud > 0.6 && bar.energy > 0.4) {
                for s in read(steps, 0) {
                    let beat = bar.beats - 4.0 + beat_of(s.at, style.swing);
                    if beat >= 0.0 {
                        out.push(drum(d, bar.time(beat), s.loud, -3.0, 0.0, s.at as u32));
                    }
                }
            }
            // The highest point of a reversed cymbal lies at 0.86 of its length.
            let secs = (bar.beat * 4.0).clamp(1.2, 2.6);
            let at = bar.end() - secs * 0.86;
            if at > 0.0 {
                out.push(effect("reverse", at, secs, 0.35 + 0.3 * style.big, -4.0));
            }
        }
        if let Some((d, steps)) = style
            .fill
            .filter(|_| bar.turn && !bar.fill && bar.energy > 0.6)
        {
            for s in read(steps, 0).iter().rev().take(2) {
                let beat = bar.beats - 4.0 + beat_of(s.at, style.swing);
                if beat >= 0.0 {
                    out.push(drum(
                        d,
                        bar.time(beat),
                        s.loud * 0.7,
                        -6.0,
                        0.0,
                        s.at as u32,
                    ));
                }
            }
        }
        if bar.part == Part::Build && next.is_some_and(|n| n.part == Part::Main) {
            let secs = ((bar.end() - way.bars[i - bar.into].at) / 0.86).min(6.0);
            let at = bar.end() - secs * 0.86;
            out.push(effect(
                "riser",
                at.max(0.0),
                secs,
                0.3 + 0.4 * style.big,
                -5.0,
            ));
        }
        let strong = bar.hit || bar.first && i > 0 && bar.energy > 0.6;
        if strong {
            struck(style, bar.at, 0.55 + 0.4 * bar.energy, out);
        }
    }
    for at in &way.loose {
        struck(style, *at, 0.7, out);
    }
    struck(style, way.end, 0.8, out);
}

fn struck(style: &Style, at: f32, loud: f32, out: &mut Vec<Event>) {
    out.push(drum(
        Drum::Crash,
        at,
        loud,
        -7.0 + 5.0 * style.big,
        0.15,
        at as u32,
    ));
    if style.big > 0.25 {
        let db = -8.0 + 7.0 * style.big;
        out.push(drum(Drum::Low, at, loud, db, 0.0, at as u32));
    }
}

pub fn play(style: &Style, way: &Way, seed: u64) -> Vec<Event> {
    let mut out = Vec::new();
    for (k, b) in style.beats.iter().enumerate() {
        let mut c = Chance::of("beat", seed * 31 + k as u64);
        line(b, style, way, &mut c, &mut out);
    }
    changes(style, way, &mut out);
    if style.beats.iter().any(|b| b.drum == Drum::Kick) {
        out.push(drum(Drum::Kick, way.end, 0.85, 0.0, 0.0, 0));
    }
    out
}
