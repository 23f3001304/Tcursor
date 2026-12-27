use super::path::{radius, size, stand};
use super::said::read;
use super::*;
use crate::edit::words::ink::{Case, Side};
use crate::edit::words::patched;
use serde_json::{json, Value};

fn words(v: Value) -> Words {
    patched(&Words::default(), &v).unwrap()
}

fn set(v: Value, room: [f32; 2]) -> Set {
    let w = words(v);
    Set::of(&read(&w.text, Case::Typed), &w, room)
}

const PAGE: [f32; 2] = [1600.0, 1000.0];

fn lines(s: &Set) -> Vec<usize> {
    s.rows.iter().map(|r| r.bits.len()).collect()
}

#[test]
fn a_short_text_stands_in_the_middle_at_its_own_size() {
    let s = set(json!({"text": "Hello you", "face": {"size": 0.1}}), PAGE);
    assert_eq!((lines(&s), s.words), (vec![8], 2));
    assert!((s.size - 108.0).abs() < 1e-3);
    let r = s.rows[0].on;
    assert!(
        (r[0] + r[2]).abs() < 1.0 && (r[1] + r[3]).abs() < 1e-3,
        "{r:?}"
    );
    assert!(s.bits.windows(2).all(|b| b[1].mid[0] > b[0].mid[0]));
}

#[test]
fn it_never_leaves_its_room() {
    let long = "Our new weekly report shows every number that matters to your team";
    for (size, fill) in [(0.1, false), (0.3, false), (0.9, false), (0.2, true)] {
        let face = json!({"size": size, "fill": fill});
        for text in [
            long,
            "Donaudampfschifffahrtsgesellschaft",
            "one\ntwo\nthree\nfour",
        ] {
            let s = set(json!({"text": text, "face": face}), [700.0, 500.0]);
            assert!(
                s.wide <= 701.0 && s.high <= 500.5,
                "{text}: {} {}",
                s.wide,
                s.high
            );
            assert_eq!(
                s.rows.iter().map(|r| r.bits.len()).sum::<usize>(),
                s.bits.len()
            );
        }
    }
}

#[test]
fn typed_lines_stay_lines_and_filled_ones_are_all_as_wide() {
    let s = set(
        json!({"text": "Hello you\nWonderful things", "face": {"fill": true}}),
        PAGE,
    );
    let wide: Vec<f32> = s.rows.iter().map(|r| r.on[2] - r.on[0]).collect();
    assert!((wide[0] - wide[1]).abs() < 2.0, "{wide:?}");
    assert!(s.bits[0].size > s.bits[9].size * 1.4);
}

#[test]
fn an_accent_has_its_own_letters_on_the_same_ground() {
    let v = json!({"text": "Make *it* big", "accent": {"size": 1.5, "font": "classic"}});
    let s = set(v, PAGE);
    assert_eq!((s.blocks.len(), s.words), (3, 3));
    let own: Vec<&Bit> = s.bits.iter().filter(|b| b.accent).collect();
    assert_eq!((own.len(), own[0].word), (2, 1));
    assert!((own[0].size - s.size * 1.5).abs() < 1e-2);
    let ground = |b: &Bit| b.mid[1] + s.blocks[b.block].text.style.face().drop * b.size;
    assert!((ground(own[0]) - ground(&s.bits[0])).abs() < 1e-2);
    assert!(own[0].mid[0] > s.bits[3].mid[0] && s.bits[6].mid[0] > own[1].mid[0]);
}

#[test]
fn an_accent_inside_a_word_stays_in_it() {
    let s = set(json!({"text": "un*believ*able"}), [300.0, 900.0]);
    assert_eq!(s.words, 1);
    assert!(s.bits.iter().all(|b| b.word == 0));
}

#[test]
fn lines_stand_at_their_side() {
    let edge = |side: Side, i: usize| {
        let mut w = words(json!({"text": "Hi\nWonderful"}));
        w.face.side = side;
        let s = Set::of(&read(&w.text, Case::Typed), &w, PAGE);
        s.rows[0].on[i] - s.rows[1].on[i]
    };
    assert!(edge(Side::Left, 0).abs() < 1e-3 && edge(Side::Right, 2).abs() < 1e-3);
    assert!(edge(Side::Middle, 0) > 50.0);
}

#[test]
fn words_that_are_read_from_the_right_run_to_the_left() {
    let s = set(
        json!({"text": "שלום *עולם* טוב", "accent": {"size": 1.2}}),
        PAGE,
    );
    let first = |word: usize| s.bits.iter().find(|b| b.word == word).unwrap().mid[0];
    assert!(first(0) > first(1) && first(1) > first(2));
}

#[test]
fn a_path_bends_the_line_and_keeps_its_length() {
    let s = set(json!({"text": "Round and round"}), PAGE);
    let long = |spot: &crate::edit::words::place::Spot| {
        let at = |i: i32| stand(&s, spot, [s.wide * i as f32 / 100.0, 0.0]).at;
        let step = |i| (at(i + 1)[0] - at(i)[0]).hypot(at(i + 1)[1] - at(i)[1]);
        (-50..50).map(step).sum::<f32>()
    };
    for path in ["arc", "circle", "straight"] {
        for bend in [0.4, -0.8] {
            let w = words(json!({"spot": {"path": path, "bend": bend}}));
            assert!((long(&w.spot) / s.wide - 1.0).abs() < 0.01, "{path}");
        }
    }
    let up = words(json!({"spot": {"path": "arc", "bend": 0.5}})).spot;
    let [mid, end] = [0.0, s.wide / 2.0].map(|x| stand(&s, &up, [x, 0.0]));
    assert!(mid.at[1] < end.at[1] && end.turn > 0.5);
    assert!((mid.at[1] + end.at[1]).abs() < 1.0);
    let round = words(json!({"spot": {"path": "circle"}})).spot;
    assert!((size(&s, &round)[0] - 2.0 * radius(&s) - s.high).abs() < 1e-3);
}

// Words in stars have letters of their own, so a line of nothing else has to find the same ground.
#[test]
fn a_line_of_only_marked_words_stands_where_a_plain_one_would() {
    let at = |text: &str| {
        let s = set(json!({"text": text, "face": {"size": 0.1}}), PAGE);
        s.rows.iter().map(|r| r.on).collect::<Vec<_>>()
    };
    let (plain, marked) = (at("One\nTwo"), at("One\n*Two*"));
    for (a, b) in plain.iter().zip(&marked) {
        assert!(
            (a[1] - b[1]).abs() < 1.0 && (a[3] - b[3]).abs() < 1.0,
            "{plain:?} {marked:?}"
        );
    }
}

#[test]
fn a_word_that_is_too_long_gets_smaller_before_it_is_cut() {
    let v = json!({"text": "Opening", "face": {"size": 0.62, "weight": 1000, "width": 130}});
    assert_eq!(lines(&set(v.clone(), [1840.0, 900.0])).len(), 1);
    let small = set(v, [120.0, 900.0]);
    assert!(small.rows.len() > 1, "too small to read otherwise");
}
