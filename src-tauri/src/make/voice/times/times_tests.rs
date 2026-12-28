use super::super::text::tokens;
use super::*;
use crate::ports::voice::fake::hum;
use crate::sound::RATE;

const SAID: &str = "Every click you make, big or small, is a decision.";

fn ms(n: usize) -> u32 {
    (n * 1000 / RATE as usize) as u32
}

#[test]
fn what_the_voice_says_itself_is_exact() {
    let (x, marks) = hum(SAID, RATE, 1.0);
    let marks: Vec<(usize, u32)> = marks.into_iter().map(|(at, n)| (at, ms(n))).collect();
    let words = tokens(SAID);
    let all = filled(&words, &marked(&words, &marks), &Levels::of(&x));
    for (w, (_, at)) in all.iter().zip(&marks) {
        assert!(w.start_ms.abs_diff(*at) <= 10, "{w:?} {at}");
    }
    // A word ends with its sound, not with the pause behind it.
    let (make, big) = (&all[3], &all[4]);
    assert_eq!(make.text, "make,");
    assert!(big.start_ms - make.end_ms > 200, "{make:?} {big:?}");
}

#[test]
fn without_marks_the_pauses_say_where_a_phrase_begins() {
    let (x, marks) = hum(SAID, RATE, 1.0);
    let (words, sound) = (tokens(SAID), Levels::of(&x));
    let known = phrases(&words, &sound);
    let at = |i: usize| known[i].map(|t| t.abs_diff(ms(marks[i].1)) <= 20);
    assert_eq!((at(0), at(4), at(7)), (Some(true), Some(true), Some(true)));
    assert_eq!(known.iter().flatten().count(), 3);
    let all = filled(&words, &known, &sound);
    for (w, (_, n)) in all.iter().zip(&marks) {
        assert!(w.start_ms.abs_diff(ms(*n)) < 200, "{w:?} {}", ms(*n));
    }
    assert!(all.windows(2).all(|w| w[0].start_ms < w[1].start_ms));
}

#[test]
fn what_was_heard_wrong_is_a_gap_and_nothing_more() {
    let word = |start_ms: u32, text: &str| CaptionWord {
        start_ms,
        end_ms: start_ms + 200,
        text: text.into(),
    };
    let words = tokens("Every click you make");
    let heard = [
        word(100, "every"),
        word(400, "clique"),
        word(700, "You"),
        word(900, "make."),
    ];
    let known = matched(&words, &heard);
    assert_eq!(known, [Some(100), None, Some(700), Some(900)]);
}

#[test]
fn silence_and_nothing_at_all_make_no_trouble() {
    let words = tokens("Two words");
    let sound = Levels::of(&[0.0; 4_800]);
    let all = filled(&words, &phrases(&words, &sound), &sound);
    assert_eq!(all.len(), 2);
    assert!(filled(&[], &[], &Levels::of(&[])).is_empty());
}

// How far a guess is from what a real voice says about itself. Without a voice on the computer there is nothing
// to measure.
#[test]
fn a_guess_is_near_what_a_real_voice_says() {
    let port = crate::platform::voice();
    let text = "Every click you make is a decision. The camera moves closer, and it stays there, until you have read the last line.";
    let (mut off, mut worst) = (Vec::new(), 0);
    for v in port
        .voices()
        .iter()
        .filter(|v| v.language.starts_with("en"))
    {
        for line in super::super::text::sentences(text) {
            let said = port.say(&line, &v.name, 1.0).unwrap();
            let x = super::super::ready::read(&said.wav, 1.0).unwrap();
            let (words, sound) = (tokens(&line), Levels::of(&x));
            let true_ones = filled(&words, &marked(&words, &said.marks), &sound);
            let guessed = filled(&words, &phrases(&words, &sound), &sound);
            for (a, b) in true_ones.iter().zip(&guessed) {
                let by = a.start_ms.abs_diff(b.start_ms);
                worst = worst.max(by);
                off.push(by);
            }
        }
    }
    if off.is_empty() {
        return;
    }
    off.sort_unstable();
    let middle = off[off.len() / 2];
    println!("{} words, middle {middle} ms, worst {worst} ms", off.len());
    assert!(middle <= 90 && worst <= 450, "{middle} {worst}");
}
