use super::drawn::settled;
use super::during;
use crate::ai::director::draft::time::{say, Clock};
use crate::edit::model::EditDoc;
use crate::edit::ops::cues;
use crate::edit::sound::SoundItem;
use crate::edit::speech::Speech;
use serde_json::Value;

// Words that end this little after the film, or run this little into each other, are not noticed.
const SLACK_MS: u32 = 120;
// So many words are said in about four seconds. That is long for a picture that does not follow.
const UNSEEN: usize = 10;

fn spoken<'a>(doc: &'a EditDoc, clock: &Clock) -> Vec<(u32, &'a SoundItem, &'a Speech)> {
    let all = doc.sounds.iter().filter(|s| !s.muted && s.gain > 0.0);
    let mut all: Vec<_> = all
        .filter_map(|s| Some((clock.nearest(s.start_ms)?, s, s.speech.as_deref()?)))
        .collect();
    all.sort_by_key(|a| a.0);
    all
}

pub fn cut_off(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let end = clock.finished_ms();
    let line = |(from, s, own): (u32, &SoundItem, &Speech)| {
        let mut lost = own.said().filter(|w| from + w.end_ms > end + SLACK_MS);
        let first = lost.next()?;
        let over = from + own.long_ms() - end;
        Some(format!(
            "The video ends while {} still speaks: \"{}\" and all after it is not heard. Make the end {} s longer or say less.",
            s.id,
            first.text,
            say(over + 500)
        ))
    };
    spoken(doc, clock).into_iter().filter_map(line).collect()
}

pub fn two_at_once(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let all = spoken(doc, clock);
    let line = |two: &[(u32, &SoundItem, &Speech)]| {
        let [(a, s, own), (b, next, _)] = two else {
            return None;
        };
        let ends = a + own.long_ms();
        (ends > b + SLACK_MS).then(|| {
            format!(
                "Two voices speak at once: {} is still speaking when {} begins. Let {} begin at {} or later.",
                s.id,
                next.id,
                next.id,
                say(clock.recorded_at(ends + 300))
            )
        })
    };
    all.windows(2).filter_map(line).collect()
}

// When something new comes into the picture, and the stretches in which it moves all by itself.
fn news(doc: &EditDoc, clock: &Clock) -> (Vec<u32>, Vec<(u32, u32)>) {
    let (mut at, mut busy) = (Vec::new(), Vec::new());
    for t in &doc.texts {
        at.extend(
            [t.start_ms, t.end_ms]
                .iter()
                .filter_map(|t| clock.nearest(*t)),
        );
    }
    for k in doc.looks.iter().filter(|k| !k.whole) {
        let Some((from, to)) = clock.nearest(k.start_ms).zip(clock.nearest(k.end_ms)) else {
            continue;
        };
        at.extend([from, to]);
        let Some(art) = k.art.as_deref() else {
            continue;
        };
        if settled(art).is_none() {
            busy.push((from, to));
        }
        art.clone().whens(&mut |w, leaves| {
            let ms = |s: f32| (s.max(0.0) * 1000.0) as u32;
            at.push(match leaves {
                Some(secs) => to.saturating_sub(ms(w.secs + secs)),
                None => from + ms(w.secs),
            });
        });
    }
    at.sort_unstable();
    (at, busy)
}

// INVARIANT: only on scenes. On a recording the picture goes on by itself.
pub fn unseen(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let scenes: Vec<(u32, u32)> = doc
        .clips
        .iter()
        .filter(|c| doc.is_scene(c))
        .map(|c| (c.src_in_ms, c.src_out_ms))
        .collect();
    let (at, busy) = news(doc, clock);
    let mut out = Vec::new();
    for (from, s, own) in spoken(doc, clock) {
        if !scenes.iter().any(|c| (c.0..c.1).contains(&s.start_ms)) {
            continue;
        }
        let words: Vec<_> = own.said().collect();
        let same = |a: u32, b: u32| {
            let (a, b) = (from + a, from + b);
            !at.iter().any(|t| (a + 1..=b).contains(t)) && !busy.iter().any(|s| s.0 < b && s.1 > a)
        };
        for run in words.chunk_by(|a, b| same(a.start_ms, b.start_ms)) {
            if run.len() < UNSEEN {
                continue;
            }
            let on = |ms: u32| clock.recorded_at(from + ms);
            let (first, last) = (&run[0], &run[run.len() - 1]);
            let text: Vec<&str> = run.iter().map(|w| w.text.as_str()).collect();
            out.push(format!(
                "Nothing new comes into the picture {} while the voice says \"{}\". Show what it speaks of, each thing on its word.",
                during((on(first.start_ms), on(last.end_ms))),
                text.join(" ")
            ));
        }
    }
    out
}

pub fn unsaid(doc: &EditDoc) -> Vec<String> {
    let all = cues::unsaid(doc).into_iter();
    all.map(|u| {
        format!(
            "{} waits for \"{}\", which nobody says while it stands. Give another word or a time.",
            u.id, u.cue
        )
    })
    .collect()
}

// The same for one op, which is not done when it asks for words that are not there.
pub fn waits(was: &EditDoc, now: &EditDoc, op: &Value) -> Option<String> {
    op.get("art")?;
    let old = cues::unsaid(was);
    let new = cues::unsaid(now).into_iter().find(|u| !old.contains(u))?;
    let said = match new.said.is_empty() {
        true => "nothing is said there".to_string(),
        false => format!("the words there are: {}", new.said),
    };
    Some(format!(
        "\"art\": nobody says \"{}\" while it stands; {said}",
        new.cue
    ))
}

#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;
