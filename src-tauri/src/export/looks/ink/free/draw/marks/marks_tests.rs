use super::*;
use crate::edit::words::{patched, Words};
use crate::export::looks::ink::free::draw::Brush;
use crate::export::looks::ink::free::{items, Ground};
use crate::export::looks::ink::pen::Page;
use serde_json::{json, Value};

const ONE: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

// The marks of a text at a moment, as (middle, size, how much is seen) in letter heights from its own middle.
fn seen(v: Value, t: f32) -> Vec<([f32; 2], [f32; 2], f32)> {
    let w = patched(&Words::default(), &v).unwrap_or_else(|e| panic!("{v}: {e}"));
    let mut pen = Pen::new(Page::of([1920.0, 1080.0], ONE));
    let ground = Ground::of(&pen.page, &w, [1600.0, 900.0]);
    let all = items(&w, &ground, t, 4.0);
    let item = all.first().expect("a text");
    let now = item.moment(item.t);
    let rest = item.rest(&now);
    let _ = Brush::of(item, &mut pen);
    let ready: Vec<Ready> = (0..item.set.bits.len())
        .filter_map(|i| item.ready(&rest, i, &now, [0.0; 3]))
        .collect();
    let em = item.set.size;
    let from_middle = |p: &Placed| [0, 1].map(|i| (p.at[4 + i] - item.at[i]) / em);
    let marks = item.marks(&mut pen, &rest, &now, &ready);
    let one = |p: &Placed| (from_middle(p), p.size.map(|v| v / em), p.alpha);
    marks.iter().map(one).collect()
}

#[test]
fn a_mark_lies_around_the_part_it_belongs_to() {
    let all = seen(json!({"text": "One two\nthree", "marks": [{}]}), 1.0);
    assert_eq!(all.len(), 1);
    let ([x, y], [w, h], alpha) = all[0];
    assert!(x.abs() < 0.01 && y.abs() < 0.01 && alpha == 1.0, "{x} {y}");
    assert!(w > 2.0 && h > 1.5, "{w} {h}");
    let words = seen(
        json!({"text": "One two\nthree", "marks": [{"by": "word"}]}),
        1.0,
    );
    assert_eq!(words.len(), 3);
    assert!(words[0].0[0] < words[1].0[0] && words[2].0[1] > words[0].0[1]);
    let says = json!({"text": "One two\nthree", "marks": [{"by": "word", "who": ["THREE!"]}]});
    assert_eq!(seen(says, 1.0).len(), 1);
    let main = |text: &str| {
        let v = json!({"text": text, "marks": [{"by": "word", "who": "accent"}]});
        let all = seen(v, 1.0);
        assert_eq!(all.len(), 1);
        all[0].0[0]
    };
    assert!(main("*One* two three") < 0.0, "the word in stars");
    assert!(main("One two three") > 0.0, "without any, the last word");
}

#[test]
fn a_caret_stands_behind_the_last_letter_that_is_there() {
    let caret = |t: f32| {
        let v = json!({"text": "abcdef", "steps": [], "marks": [{"x": "tip_x", "wide": "0.1"}],
            "play": [{"by": "letter", "alpha": "step(i * 0.1, t)"}]});
        seen(v, t)[0].0[0]
    };
    let at = [0.05, 0.25, 0.45, 2.0].map(caret);
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{at:?}");
    assert!((at[0] + at[3]).abs() < at[3], "it ends at the end");
}

#[test]
fn a_mark_moves_with_its_part_and_counts_its_lines() {
    let v = json!({"text": "One\ntwo\nthree", "play": [{"by": "line", "x": "2", "alpha": "step(line, t)"}],
        "marks": [{"by": "line"}, {"high": "rows"}]});
    let all = seen(v, 1.5);
    assert_eq!(all.len(), 4);
    assert!((all[0].0[0] - 2.0).abs() < 0.01, "{:?}", all[0]);
    assert!(all[2].2 == 0.0 && all[1].2 == 1.0);
    assert!((all[3].1[1] - 2.0).abs() < 1e-3, "two lines have begun");
}

#[test]
fn letters_are_only_seen_inside_a_mark_that_holds_them() {
    let v = json!({"text": "open", "marks": [{"wide": "1", "holds": true}]});
    let w = patched(&Words::default(), &v).unwrap();
    let mut pen = Pen::new(Page::of([1920.0, 1080.0], ONE));
    let ground = Ground::of(&pen.page, &w, [1600.0, 900.0]);
    items(&w, &ground, 1.0, 4.0)[0].draw(&mut pen);
    let quads = pen.done().quads;
    let letters = quads.iter().filter(|q| q.0[1][2] == 1.0);
    let half: Vec<f32> = letters.map(|q| q.0[9][2]).collect();
    assert!(
        !half.is_empty() && half.iter().all(|h| *h < 200.0),
        "{half:?}"
    );
}
