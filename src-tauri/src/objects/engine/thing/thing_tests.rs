use super::memory::{back, BACK};
use super::*;
use crate::edit::object::Kind;

#[test]
fn planes_become_fields() {
    // Three planes of two fields.
    assert_eq!(
        by_field(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2),
        [1.0, 3.0, 5.0, 2.0, 4.0, 6.0]
    );
}

#[test]
fn a_mask_gets_larger_around_its_middle() {
    let big = larger(&[0.0, 8.0, 0.0, 8.0], 2, 8);
    assert_eq!(big[..8], [0.0, 0.0, 1.0, 3.0, 5.0, 7.0, 8.0, 8.0]);
    assert_eq!(big[..8], big[56..]);
}

#[test]
fn the_oldest_stands_in_while_there_are_too_few() {
    assert_eq!(back(2, 4).collect::<Vec<_>>(), [0, 1, 1, 1]);
    assert_eq!(back(9, 3).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(back(0, 2).collect::<Vec<_>>(), [0, 0]);
}

#[test]
fn only_plain_clicks_mean_all_of_it() {
    let ask = |rect: Option<[f32; 4]>, points: &[[f32; 3]]| Ask {
        kind: Kind::Thing,
        points: points.to_vec(),
        rect,
        size: (1280, 720),
    };
    let (on, off) = ([0.4, 0.4, 1.0], [0.5, 0.5, 0.0]);
    let two = ask(None, &[on, [0.5, 0.4, 1.0]]);
    assert!(means_all(&ask(None, &[on]), true) && means_all(&two, false));
    assert!(!means_all(&two, true), "something on the card");
    assert!(!means_all(&ask(None, &[on, off]), false));
    assert!(!means_all(&ask(Some([0.1, 0.1, 0.5, 0.5]), &[]), false));
}

#[test]
fn what_the_model_doubts_is_not_there() {
    // As it was measured: the thing itself, one that has come back larger, one that is small, and then a hand in a
    // crowd after a cut.
    assert!(is_there(9.1, 0.987) && is_there(4.3, 0.991) && is_there(7.0, 0.86));
    assert!(!is_there(1.63, 0.714) && !is_there(1.47, 0.572) && !is_there(-4.6, 0.9));
}

fn kept(v: f32) -> Kept {
    Kept {
        fields: vec![v; FIELDS * 64],
        place: vec![0.5; FIELDS * 64],
        note: vec![-v; DEEP],
    }
}

#[test]
fn it_remembers_the_first_and_the_last_ones() {
    let ages = |many: usize| (0..many).map(|i| vec![i as f32; 64]).collect();
    assert!(Ages::new(ages(3)).is_none());
    let ages = Ages::new(ages(BACK)).unwrap();
    let mut m = Memory::default();
    assert!(m.is_empty() && m.told(&ages, |t| Ok(t.clone())).is_err());
    m.begin(kept(1.0));
    (2..=20).for_each(|i| m.add(kept(i as f32)));
    let mut ago = Vec::new();
    let aged = |t: &Tensor| {
        ago = t.data.iter().map(|v| (v * 15.0).round() as i32).collect();
        Ok(tensor(&[16, 64], vec![9.0; 16 * 64]))
    };
    let [all, places] = m.told(&ages, aged).unwrap();
    let field = |i: usize| all.data[i * FIELDS * 64];
    assert_eq!([0, 1, 2, 6].map(field), [1.0, 20.0, 19.0, 15.0]);
    let age = |i: usize| places.data[i * FIELDS * 64] - 0.5;
    assert_eq!([0, 1, 2, 6].map(age), [6.0, 0.0, 1.0, 5.0]);
    assert_eq!((ago[0], ago[1], ago[15]), (20, 1, 15));
    let notes = &all.data[BACK * FIELDS * 64..];
    assert_eq!(
        (notes[0], notes[DEEP], notes.len()),
        (-1.0, -20.0, 16 * DEEP)
    );
    assert_eq!(all.shape, [(BACK * FIELDS + 64) as i64, 1, 64]);
}
