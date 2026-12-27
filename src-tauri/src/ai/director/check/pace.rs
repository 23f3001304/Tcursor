use super::{during, meet, Words};
use crate::ai::context::moments::{Moment, What};
use crate::ai::director::draft::blocks::{Block, BlockKind};
use crate::ai::director::draft::time::{say, Clock};
use crate::edit::model::EditDoc;

const READ_START_MS: u32 = 600;
const READ_WORD_MS: u32 = 300;
const READ_LEAST_MS: u32 = 1_500;
const DEAD_MS: u32 = 3_000;
// How far a cut may reach into a word: its edges are measured no better than this.
const WORD_EDGE_MS: u32 = 80;

pub fn read_ms(words: u32) -> u32 {
    (READ_START_MS + READ_WORD_MS * words).max(READ_LEAST_MS)
}

pub fn gone(all: &[Block], clock: &Clock) -> Vec<String> {
    let hidden = |b: &&Block| {
        !matches!(
            b.kind,
            BlockKind::Cut | BlockKind::Speed | BlockKind::Clip | BlockKind::Caption
        ) && b.from < b.to
            && clock.shown_ms(b.from, b.to) == 0
    };
    all.iter()
        .filter(hidden)
        .map(|b| {
            format!(
                "{} {} lies wholly in a part that is cut out. Move or remove it.",
                b.op(),
                b.id
            )
        })
        .collect()
}

// INVARIANT: reading time is time in the FINISHED video. A title over a part that plays twice as
// fast stands there half as long.
pub fn unread(words: &[Words], clock: &Clock) -> Vec<String> {
    words
        .iter()
        .filter_map(|w| {
            let shown = clock.shown_ms(w.span.0, w.span.1);
            let need = read_ms(w.count);
            (shown > 0 && shown < need).then(|| {
                format!(
                    "{} (\"{}\") shows for {} s, but reading {} words takes about {} s. Make it longer or say less.",
                    w.id,
                    w.first,
                    say(shown),
                    w.count,
                    say(need)
                )
            })
        })
        .collect()
}

pub fn cut_words(doc: &EditDoc) -> Vec<String> {
    let mut out = Vec::new();
    for c in &doc.cuts {
        for (edge, is) in [(c.start_ms, "starts"), (c.end_ms, "ends")] {
            let words = doc.captions.iter().flat_map(|c| &c.words);
            let inside = words
                .filter(|w| w.start_ms + WORD_EDGE_MS < edge && edge + WORD_EDGE_MS < w.end_ms)
                .last();
            if let Some(w) = inside {
                out.push(format!(
                    "cut {} {is} in the middle of the word \"{}\" ({}). Move that edge out of it.",
                    c.id,
                    w.text,
                    during((w.start_ms, w.end_ms))
                ));
            }
        }
    }
    out
}

pub fn dead(moments: &[Moment], all: &[Block], clock: &Clock) -> Vec<String> {
    let busy = |s: (u32, u32)| {
        all.iter().any(|b| {
            matches!(b.kind, BlockKind::Text | BlockKind::Look | BlockKind::Mark)
                && b.from < b.to
                && meet((b.from, b.to), s).is_some()
        })
    };
    moments
        .iter()
        .filter(|m| matches!(m.what, What::Quiet(_)))
        .map(|m| (m.from, m.to))
        .filter(|&s| clock.shown_ms(s.0, s.1) > DEAD_MS && !busy(s))
        .map(|s| {
            format!(
                "Nothing happens {}. Cut most of it or speed it up.",
                during(s)
            )
        })
        .collect()
}
