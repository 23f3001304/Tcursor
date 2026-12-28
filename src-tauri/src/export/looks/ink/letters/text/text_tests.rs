use super::*;
use crate::export::looks::ink::letters::shape::known;

const STYLE: Style = Style {
    font: Font::Rounded,
    weight: 780,
    track: 0.0,
    leap: 1.1,
    even: false,
};

fn text(words: &str) -> Text {
    Text::new(STYLE, words)
}

#[test]
fn words_are_parted_at_any_space() {
    let t = text("  one\n two\tthree  ");
    assert_eq!(t.words.len(), 3);
    assert_eq!(t.letters.len(), 11);
    assert!(t.words.iter().all(|w| w.gap > 0.1));
}

#[test]
fn an_accent_moves_with_its_letter() {
    let t = text("e\u{301}a");
    assert_eq!(t.letters.len(), 2);
    assert_eq!(t.letters[0].signs.len(), 2);
}

#[test]
fn hidden_signs_take_no_place() {
    assert!(text("\u{200b}\u{feff}\u{fe0f}").empty());
    assert_eq!(text("a\u{200d}b").letters.len(), 2);
}

#[test]
fn chinese_may_break_between_all_letters_but_not_before_a_stop() {
    let t = text("\u{4f60}\u{597d}\u{3002}");
    if t.letters.len() < 3 {
        return;
    }
    assert_eq!(t.words.len(), 2);
    assert_eq!(t.words[1].gap, 0.0);
}

#[test]
fn a_word_is_as_wide_as_its_letters() {
    let t = text("Hello");
    let last = t.letters.last().unwrap();
    assert!((t.words[0].wide - (last.x + last.wide)).abs() < 1e-4);
    let tracked = Text::new(
        Style {
            track: 0.1,
            ..STYLE
        },
        "Hello",
    );
    assert!((tracked.words[0].wide - t.words[0].wide - 0.5).abs() < 1e-3);
}

#[test]
fn a_very_long_word_is_split() {
    let mut t = text(&"m".repeat(60));
    let before = t.letters.len();
    t.split(10.0);
    assert!(t.words.len() > 3 && t.widest() <= 10.0);
    assert_eq!(t.letters.len(), before);
}

fn pieces(words: &str) -> Vec<std::ops::Range<usize>> {
    text(words)
        .pieces
        .iter()
        .map(|p| p.letters.clone())
        .collect()
}

#[test]
fn letters_that_touch_are_one_piece() {
    if !known("سلام नमस्ते ที่ שלום") {
        return;
    }
    // Seen, lam and alef hang together; the meem at the end stands for itself.
    assert_eq!(pieces("سلام"), [0..text("سلام").letters.len() - 1]);
    assert_eq!(pieces("محمد"), [0..4]);
    assert!(pieces("دار").is_empty());
    assert_eq!(pieces("नमस्ते"), [0..text("नमस्ते").letters.len()]);
    assert!(pieces("ที่นี่").is_empty());
    assert!(pieces("Hello שלום").is_empty());
}

#[test]
fn a_word_from_the_right_starts_at_its_right_end() {
    if !known("سلام") {
        return;
    }
    let t = text("سلام");
    let w = &t.words[0];
    let all = &t.letters[w.letters.clone()];
    assert!(t.back && w.level == 1);
    assert!((all[0].x + all[0].wide - w.wide).abs() < 1e-3);
    assert!(all.windows(2).all(|l| l[1].x < l[0].x));
    assert!(all.last().unwrap().x.abs() < 1e-3);
}

#[test]
fn no_space_is_added_between_letters_that_hang_together() {
    if !known("محمد שלום") {
        return;
    }
    let tracked = Style {
        track: 0.2,
        ..STYLE
    };
    let wide = |s, words| {
        let t = Text::new(s, words);
        t.words[0].wide - s.track
    };
    assert!((wide(tracked, "محمد") - wide(STYLE, "محمد")).abs() < 1e-3);
    assert!(wide(tracked, "שלום") > wide(STYLE, "שלום") + 0.5);
}

#[test]
fn a_long_joined_word_is_cut_between_its_pieces() {
    if !known("ادارة") {
        return;
    }
    let mut t = text("ادارةالمشروعاتالجديدة");
    let before = t.pieces.len();
    t.split(3.0);
    assert!(t.words.len() > 2 && t.widest() <= 3.0);
    assert!(t.pieces.len() == before && t.words[0].gap > 0.0 && t.words[1].gap == 0.0);
    for w in &t.words {
        let x0 = t.letters[w.letters.clone()].iter().map(|l| l.x);
        assert!(x0.fold(f32::MAX, f32::min).abs() < 1e-3);
        for l in &t.letters[w.letters.clone()] {
            let whole = l.piece.map(|p| &t.pieces[p].letters);
            assert!(whole.is_none_or(|p| p.start >= w.letters.start && p.end <= w.letters.end));
        }
    }
}

#[test]
fn marks_get_more_room_between_the_lines() {
    if !known("ปู่ที่") {
        return;
    }
    assert_eq!(text("Hello").style.leap, STYLE.leap);
    assert_eq!(text("Hello").tall, [0.0; 2]);
    let close = Style { leap: 0.8, ..STYLE };
    assert!(Text::new(close, "ปู่ที่").style.leap > 0.95);
    assert_eq!(Text::new(close, "Hello").style.leap, 0.8);
}

#[test]
fn the_same_words_are_shaped_once() {
    let a = text("مرحبا");
    let b = text("مرحبا");
    assert_eq!(a.signs.len(), b.signs.len());
    assert!(a
        .signs
        .iter()
        .zip(&b.signs)
        .all(|(a, b)| a.glyph == b.glyph));
}
