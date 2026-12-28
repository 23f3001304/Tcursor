use super::*;
use crate::export::looks::ink::letters::fonts::Font;
use crate::export::looks::ink::letters::shape::known;
use crate::export::looks::ink::letters::text::Style;

const STYLE: Style = Style {
    font: Font::Rounded,
    weight: 780,
    track: -0.02,
    leap: 1.1,
    even: false,
};
const LONG: &str = "Our new weekly report shows every number that matters to your team";

fn room(wide: f32, high: f32, rows: usize) -> Room {
    Room { wide, high, rows }
}

fn fit(words: &str, size: f32, room: Room, align: Align) -> Block {
    Block::fit(Text::new(STYLE, words), size, room, align)
}

#[test]
fn short_words_keep_their_size_and_stay_on_one_line() {
    let b = fit("Hello", 200.0, room(1600.0, 800.0, 4), Align::Middle);
    assert_eq!((b.size, b.lines.len()), (200.0, 1));
    assert!((b.lines[0].x + b.wide / 2.0).abs() < 0.01);
}

#[test]
fn long_words_wrap_first_and_then_get_smaller() {
    let b = fit(LONG, 200.0, room(1600.0, 800.0, 4), Align::Middle);
    assert!(b.lines.len() > 1 && b.wide <= 1600.5 && b.high <= 800.5);
    let tight = fit(LONG, 200.0, room(600.0, 200.0, 4), Align::Middle);
    assert!(tight.size < b.size && tight.wide <= 600.5 && tight.high <= 200.5);
}

#[test]
fn lines_are_about_equally_long() {
    let b = fit(LONG, 100.0, room(1500.0, 800.0, 6), Align::Left);
    let least = b.lines.iter().map(|l| l.wide).fold(f32::MAX, f32::min);
    assert!(least > b.wide * 0.55, "{least} of {}", b.wide);
}

#[test]
fn every_letter_lies_within_its_block() {
    for align in [Align::Left, Align::Middle, Align::Right] {
        let b = fit(LONG, 120.0, room(900.0, 900.0, 8), align);
        let x0 = match align {
            Align::Left => 0.0,
            Align::Middle => -b.wide / 2.0,
            Align::Right => -b.wide,
        };
        for s in &b.spots {
            assert!(s.x > x0 - 0.1 && s.x + s.wide < x0 + b.wide + 0.1);
            assert!(s.y.abs() < b.high / 2.0);
        }
    }
}

#[test]
fn a_list_keeps_its_size_and_takes_more_lines() {
    let b = Block::at(Text::new(STYLE, LONG), 60.0, 500.0, Align::Left);
    assert_eq!(b.size, 60.0);
    assert!(b.lines.len() > 3 && b.wide <= 500.5);
    let one = Block::at(Text::new(STYLE, "Hi"), 60.0, 500.0, Align::Left);
    assert_eq!((one.size, one.lines.len()), (60.0, 1));
}

#[test]
fn no_words_are_an_empty_block() {
    for b in [
        fit("", 100.0, room(500.0, 500.0, 3), Align::Middle),
        Block::at(Text::new(STYLE, " "), 100.0, 500.0, Align::Left),
    ] {
        assert!(b.empty() && b.wide == 0.0 && b.high == 0.0);
    }
}

#[test]
fn a_word_and_its_edges_can_be_found() {
    let b = fit("one two three", 100.0, room(2000.0, 500.0, 1), Align::Left);
    let on = b.word(&b.lines[0], 1);
    assert_eq!(on, 3..6);
    let [x0, x1] = b.span(on);
    assert!(x0 > b.span(0..3)[1] && x1 < b.span(6..11)[0]);
    assert_eq!(b.span(2..2), [0.0, 0.0]);
}

// The words of a line from left to right, as numbers.
fn seen(words: &str) -> Vec<usize> {
    let b = fit(words, 100.0, room(9000.0, 500.0, 1), Align::Left);
    let mut all: Vec<(f32, usize)> = b.spots.iter().map(|s| (s.x, s.word)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut all: Vec<usize> = all.into_iter().map(|s| s.1).collect();
    all.dedup();
    all
}

#[test]
fn mixed_words_stand_in_the_order_in_which_they_are_read() {
    if !known("مرحبا") {
        return;
    }
    assert_eq!(seen("one two three"), [0, 1, 2]);
    assert_eq!(seen("مرحبا بك هنا"), [2, 1, 0]);
    // The English words keep their own order inside of the Arabic line, and the other way round.
    assert_eq!(seen("مرحبا New York هنا"), [3, 1, 2, 0]);
    assert_eq!(seen("Say مرحبا بك now"), [0, 2, 1, 3]);
    // A sign without a space goes with its word, on its left.
    assert_eq!(seen("مرحبا Tom!"), [2, 1, 0]);
}

#[test]
fn words_do_not_lie_on_each_other_in_a_mixed_line() {
    if !known("نسخة") {
        return;
    }
    let b = fit(
        "نسخة Beta رقم 24 جديدة!",
        100.0,
        room(9000.0, 500.0, 1),
        Align::Left,
    );
    let line = &b.lines[0];
    let mut all: Vec<[f32; 2]> = line
        .words
        .clone()
        .map(|w| b.span(b.word(line, w)))
        .collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert!(all.windows(2).all(|w| w[1][0] > w[0][1] - 3.0), "{all:?}");
    assert!(all[0][0] > -0.1 && all[all.len() - 1][1] < b.wide + 0.1);
}

#[test]
fn lines_from_the_right_end_at_the_right() {
    if !known("هذا") {
        return;
    }
    let words = "هذا تقرير جديد يعرض كل الأرقام المهمة لفريقك في مكان واحد";
    let b = fit(words, 120.0, room(900.0, 900.0, 8), Align::Left);
    assert!(b.lines.len() > 1);
    for l in &b.lines {
        assert!((l.x + l.wide - b.wide).abs() < 0.1);
        let [x0, x1] = b.span(l.spots.clone());
        assert!((x0 - l.x).abs() < 0.1 && (x1 - b.wide).abs() < 0.1);
        let first = &b.spots[l.spots.start];
        assert!((first.x + first.wide - b.wide).abs() < 0.1);
    }
    assert_eq!(b.inset(b.wide + 50.0, true), 50.0);
    assert_eq!(b.inset(b.wide + 50.0, false), 0.0);
}

#[test]
fn tied_words_stay_on_one_line() {
    if !known("مرحبا") {
        return;
    }
    let words = "مرحبا Tom! مرحبا Tom! مرحبا Tom! مرحبا Tom!";
    let b = fit(words, 120.0, room(700.0, 900.0, 8), Align::Middle);
    assert!(b.lines.len() > 2);
    for l in &b.lines {
        assert!(!b.text.words[l.words.start].tied);
    }
}

#[test]
fn joined_letters_move_as_one_group() {
    if !known("سلام") {
        return;
    }
    let units = |words| fit(words, 100.0, room(2000.0, 500.0, 1), Align::Left).units();
    assert_eq!(units("abc"), [0..1, 1..2, 2..3]);
    let all = units("سلام");
    assert!(all.len() == 2 && all[1].len() == 1, "{all:?}");
}
