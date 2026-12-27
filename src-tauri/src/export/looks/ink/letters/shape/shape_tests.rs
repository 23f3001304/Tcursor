use super::*;
use crate::export::looks::ink::letters::fonts::{face, Font as Kind};

fn flow(words: &str) -> Flow {
    Flow::new(face(Kind::Rounded, 780), words)
}

// The numbers of the glyphs of each letter, in reading order.
fn glyphs(words: &str) -> Vec<Vec<u16>> {
    let letter = |b: Bit| match b {
        Bit::Letter { parts, .. } => Some(parts.iter().map(|p| p.id).collect()),
        Bit::Sign(_) => None,
    };
    let runs = flow(words).runs.into_iter();
    runs.flat_map(|r| r.bits).filter_map(letter).collect()
}

fn levels(words: &str) -> Vec<u8> {
    flow(words).runs.iter().map(|r| r.level).collect()
}

#[test]
fn arabic_letters_take_their_joined_forms() {
    if !known("سلام") {
        return;
    }
    let word = glyphs("سلام");
    // The lam and the alef after it take a form of their own, in some fonts as one glyph.
    assert!(word.len() == 4 || word.len() == 3);
    for (i, letter) in ["س", "ل", "ا", "م"]
        .into_iter()
        .enumerate()
        .take(word.len())
    {
        let alone = glyphs(letter);
        assert_eq!(alone.len(), 1);
        assert_eq!(word[i] == alone[0], i == 3, "{i}");
    }
}

#[test]
fn a_mark_belongs_to_its_letter() {
    if !known("क्षि ที่ سَلَام") {
        return;
    }
    assert_eq!(glyphs("क्षि").len(), 1);
    assert_eq!(glyphs("नमस्ते").len(), 3);
    assert_eq!(glyphs("ที่").len(), 1);
    assert_eq!(glyphs("سَلَام").len(), glyphs("سلام").len());
}

#[test]
fn mixed_lines_know_their_directions() {
    if !known("مرحبا") {
        return;
    }
    assert_eq!(levels("Hello you"), [0, 0]);
    assert_eq!(levels("مرحبا بك"), [1, 1]);
    assert_eq!(levels("مرحبا Tom 24"), [1, 2, 2]);
    assert_eq!(levels("Say سلام now"), [0, 1, 0]);
    assert!(flow("مرحبا Tom").back && !flow("Tom مرحبا").back);
    let tied = |words: &str| -> Vec<bool> { flow(words).runs.iter().map(|r| r.tied).collect() };
    assert_eq!(tied("مرحبا Tom!"), [false, false, true]);
}

#[test]
fn thai_may_break_between_its_words() {
    if !known("สวัสดีครับ") {
        return;
    }
    let runs = flow("สวัสดีครับ").runs;
    assert!(runs.len() > 1 && runs[1..].iter().all(|r| r.air.is_none() && !r.tied));
}

#[test]
fn an_emoji_is_one_letter_with_its_own_colours() {
    if picture("😀").is_none() {
        return;
    }
    let one = |words: &str| {
        let bits: Vec<Bit> = flow(words).runs.into_iter().flat_map(|r| r.bits).collect();
        match &bits[..] {
            [Bit::Letter { coloured, wide, .. }] => *coloured && *wide > 0.8 && *wide < 1.6,
            _ => false,
        }
    };
    for words in [
        "😀",
        "❤\u{fe0f}",
        "👍🏽",
        "👨‍👩‍👧",
        "3\u{fe0f}\u{20e3}",
        "🏳\u{fe0f}‍🌈",
    ] {
        assert!(one(words), "{words}");
    }
    let plain = flow("❤").runs.into_iter().flat_map(|r| r.bits);
    assert!(plain.into_iter().all(|b| matches!(b, Bit::Sign('❤'))));
}
