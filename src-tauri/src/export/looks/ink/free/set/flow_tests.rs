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
    let more = Grown {
        weight: 300.0,
        width: 40.0,
        ..SAME
    };
    let by = [SAME, more, SAME, SAME];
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
    let wider = |i: i32| Grown {
        width: i as f32 * 12.0 - 20.0,
        ..SAME
    };
    let by: Vec<Grown> = (0..6).map(wider).collect();
    let now = s.grown(&by, Side::Middle, true);
    let (was, is) = (ends(&s.bits), ends(&now));
    near(is[0], was[0], 0.5);
    near(is[1], was[1], 0.5);
    assert!(now[5].wide > s.bits[5].wide && now[0].wide < s.bits[0].wide);
}

#[test]
fn what_does_not_grow_does_not_move() {
    let s = set(&words("still\nhere"));
    let now = s.grown(&vec![SAME; s.bits.len()], Side::Middle, false);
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

fn with_room(s: &Set, room: impl Fn(&Bit) -> f32) -> Vec<Bit> {
    let one = |b: &Bit| Grown {
        room: room(b),
        ..SAME
    };
    let by: Vec<Grown> = s.bits.iter().map(one).collect();
    s.grown(&by, Side::Left, false)
}

#[test]
fn a_word_without_room_leaves_one_space_behind() {
    let (s, plain) = (set(&words("we really mean it")), set(&words("we mean it")));
    let now = with_room(&s, |b| if b.word == 1 { 0.0 } else { 1.0 });
    let left: Vec<&Bit> = now.iter().filter(|b| b.word != 1).collect();
    for (a, b) in left.iter().zip(&plain.bits) {
        near(
            a.mid[0] - left[0].mid[0],
            b.mid[0] - plain.bits[0].mid[0],
            0.02,
        );
    }
    // The first word of a line takes its space along too.
    let now = with_room(&s, |b| if b.word == 0 { 0.0 } else { 1.0 });
    near(
        now[2].mid[0] - now[2].wide / 2.0,
        s.bits[0].mid[0] - s.bits[0].wide / 2.0,
        0.02,
    );
}

#[test]
fn a_word_keeps_its_letters_together_in_a_place_of_any_size() {
    let s = set(&words("we really mean it"));
    for word in [0.0, 0.5, 1.4] {
        let one = |b: &Bit| Grown {
            word: if b.word == 1 { word } else { 1.0 },
            ..SAME
        };
        let by: Vec<Grown> = s.bits.iter().map(one).collect();
        let now = s.grown(&by, Side::Left, false);
        let of = |bits: &[Bit]| -> Vec<f32> {
            let own = bits.iter().filter(|b| b.word == 1);
            own.map(|b| b.mid[0] + b.aside).collect()
        };
        let (a, b) = (of(&s.bits), of(&now));
        for i in 1..a.len() {
            near(b[i] - b[0], a[i] - a[0], 0.02);
        }
        let own: Vec<&Bit> = now.iter().filter(|b| b.word == 1).collect();
        let (f, l) = (own[0], own[own.len() - 1]);
        let mid = |half: fn(&Bit) -> f32, by: fn(&Bit) -> f32| {
            (f.mid[0] + by(f) - half(f) + l.mid[0] + by(l) + half(l)) / 2.0
        };
        let (place, drawn) = (
            mid(|b| b.takes / 2.0, |_| 0.0),
            mid(|b| b.wide / 2.0, |b| b.aside),
        );
        near(place, drawn, 0.02);
        near(f.takes, f.wide * word, 0.02);
        assert!(now.iter().all(|b| b.word == 1 || b.aside == 0.0));
    }
}

#[test]
fn first_letters_alone_become_one_word() {
    let s = set(&words("as soon as"));
    let first = |b: &Bit| {
        b.mid[0]
            == s.bits
                .iter()
                .filter(|c| c.word == b.word)
                .map(|c| c.mid[0])
                .fold(f32::MAX, f32::min)
    };
    let now = with_room(&s, |b| first(b) as u8 as f32);
    let left: Vec<&Bit> = now
        .iter()
        .zip(&s.bits)
        .filter(|(_, b)| first(b))
        .map(|(a, _)| a)
        .collect();
    for w in left.windows(2) {
        near(
            w[1].mid[0] - w[1].wide / 2.0,
            w[0].mid[0] + w[0].wide / 2.0,
            0.02,
        );
    }
    let half = with_room(&s, |b| 0.5 + 0.5 * first(b) as u8 as f32);
    assert!(ends(&half)[1] > ends(&now)[1] && ends(&half)[1] < ends(&s.bits)[1]);
}
