use super::super::super::set::said::read;
use super::*;
use crate::edit::words::ink::Case;
use crate::edit::words::Words;

fn words(text: &str) -> Words {
    Words {
        text: text.into(),
        ..Words::default()
    }
}

fn set(w: &Words) -> Set {
    Set::of(&read(&w.text, Case::Typed), w, [1700.0, 1000.0])
}

fn ends(bits: &[Bit]) -> [f32; 2] {
    let (a, b) = (&bits[0], &bits[bits.len() - 1]);
    [a.mid[0] - a.wide / 2.0, b.mid[0] + b.wide / 2.0]
}

fn near(a: f32, b: f32, by: f32) {
    assert!((a - b).abs() <= by, "{a} is not {b}");
}

#[test]
fn a_line_makes_room_for_letters_that_grow() {
    let s = set(&words("grow"));
    let by = [[0.0; 2], [300.0, 40.0], [0.0; 2], [0.0; 2]];
    let now = s.grown(&by, Side::Middle, false);
    assert!(now[1].wide > s.bits[1].wide * 1.1);
    let (was, is) = (ends(&s.bits), ends(&now));
    let more = now[1].wide - s.bits[1].wide;
    near(is[1] - is[0], was[1] - was[0] + more, 0.01);
    near(is[0] + is[1], was[0] + was[1], 0.01);
    let gap =
        |b: &[Bit], i: usize| b[i + 1].mid[0] - b[i + 1].wide / 2.0 - b[i].mid[0] - b[i].wide / 2.0;
    (0..3).for_each(|i| near(gap(&now, i), gap(&s.bits, i), 0.01));
    let left = s.grown(&by, Side::Left, false);
    near(ends(&left)[0], was[0], 0.01);
}

#[test]
fn a_steady_line_stays_as_long_as_it_is() {
    let s = set(&words("steady"));
    let by: Vec<Grown> = (0..6).map(|i| [0.0, i as f32 * 12.0 - 20.0]).collect();
    let now = s.grown(&by, Side::Middle, true);
    let (was, is) = (ends(&s.bits), ends(&now));
    near(is[0], was[0], 0.5);
    near(is[1], was[1], 0.5);
    assert!(now[5].wide > s.bits[5].wide && now[0].wide < s.bits[0].wide);
}

#[test]
fn what_does_not_grow_does_not_move() {
    let s = set(&words("still\nhere"));
    let now = s.grown(&vec![[0.0; 2]; s.bits.len()], Side::Middle, false);
    let all = now.iter().zip(&s.bits);
    assert!(all.clone().all(|(a, b)| a.mid == b.mid && a.own == b.own));
}

#[test]
fn the_lines_of_a_block_are_all_as_long() {
    let mut w = words("every single thing\nyou do on a screen\nis kept as it was");
    w.face.block = true;
    w.face.size = 0.16;
    let s = set(&w);
    assert_eq!(s.rows.len(), 3);
    for r in &s.rows {
        near(r.on[2] - r.on[0], 1700.0, 1.0);
    }
    // The letters do it, not their size.
    let sizes: Vec<f32> = s.blocks.iter().map(|b| b.size).collect();
    near(sizes[0] / sizes[1], 1.0, 0.02);
}
