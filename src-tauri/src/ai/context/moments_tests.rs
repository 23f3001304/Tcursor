use super::*;
use crate::ai::context::take::tests::{ev, take};
use crate::edit::captions::{Caption, CaptionWord};
use crate::events::model::EventKind::{Down, Move};
use crate::events::track::cursortype::CursorTrack;

fn caption(from: u32, to: u32, text: &str) -> Caption {
    Caption {
        id: format!("c{from}"),
        start_ms: from,
        end_ms: to,
        text: text.into(),
        words: vec![],
    }
}
fn spans(m: &[Moment], like: What) -> Vec<(u32, u32)> {
    let same = |x: &&Moment| std::mem::discriminant(&x.what) == std::mem::discriminant(&like);
    m.iter().filter(same).map(|x| (x.from, x.to)).collect()
}

#[test]
fn quiet_reaches_both_ends_and_typing_is_never_quiet() {
    let mut t = take(20_000, vec![ev(3_000, Down, 9, 9), ev(12_000, Down, 9, 9)]);
    t.typing = (0..8).map(|i| 5_000 + i * 500).collect();
    let m = collect(&t);
    assert_eq!(
        spans(&m, What::Quiet(1)),
        [
            (0, 3_000),
            (3_000, 5_000),
            (8_500, 12_000),
            (12_000, 20_000)
        ]
    );
    assert_eq!(spans(&m, What::Typing(1)), [(5_000, 8_500)]);
}

#[test]
fn a_still_stretch_with_sound_is_idle_and_not_quiet() {
    let mut t = take(20_000, vec![ev(0, Move, 0, 0), ev(20_000, Move, 0, 0)]);
    t.silence = Some(vec![(4_000, 9_000)]);
    let m = collect(&t);
    assert_eq!(spans(&m, What::Quiet(1)), [(4_000, 9_000)]);
    assert_eq!(spans(&m, What::Idle(1)), [(0, 4_000), (9_000, 20_000)]);
}

#[test]
fn nothing_is_quiet_while_someone_is_being_quoted() {
    let mut t = take(12_000, vec![]);
    let mut c = caption(2_000, 9_000, "hello there");
    c.words = vec![
        CaptionWord {
            start_ms: 2_000,
            end_ms: 3_000,
            text: "hello".into(),
        },
        CaptionWord {
            start_ms: 8_000,
            end_ms: 9_000,
            text: "there".into(),
        },
    ];
    t.doc.captions = vec![c];
    assert_eq!(
        spans(&collect(&t), What::Quiet(1)),
        [(0, 2_000), (3_000, 8_000), (9_000, 12_000)]
    );
}

#[test]
fn captions_that_follow_each_other_become_one_line_up_to_the_cap() {
    let mut t = take(60_000, vec![]);
    t.doc.captions = vec![
        caption(1_000, 2_000, "First we open"),
        caption(2_100, 3_000, "the  settings"),
        caption(9_000, 10_000, "and then"),
        caption(10_000, 14_000, &"word ".repeat(60)),
    ];
    let said: Vec<Moment> = collect(&t)
        .into_iter()
        .filter(|m| matches!(m.what, What::Said(_)))
        .collect();
    assert_eq!(
        said[0],
        Moment::new(
            1_000,
            3_000,
            What::Said("First we open the settings".into())
        )
    );
    assert_eq!(said.len(), 3);
    let What::Said(long) = &said[2].what else {
        panic!()
    };
    assert!(long.ends_with("word...") && long.chars().count() <= SAID_MAX + 3);
}

#[test]
fn a_single_key_is_not_typing() {
    let mut t = take(9_000, vec![]);
    t.typing = vec![1_000, 4_000, 4_300, 4_600];
    assert_eq!(spans(&collect(&t), What::Typing(1)), [(4_000, 4_600)]);
}

#[test]
fn a_text_field_lasts_until_the_cursor_changes_and_a_flicker_is_not_one() {
    let mut t = take(9_000, vec![]);
    t.cursor = CursorTrack {
        samples: vec![
            (1_000, CursorType::IBeam),
            (3_000, CursorType::Arrow),
            (4_000, CursorType::IBeam),
            (4_033, CursorType::Arrow),
            (6_000, CursorType::IBeam),
        ],
    };
    assert_eq!(
        spans(&collect(&t), What::Field),
        [(1_000, 3_000), (6_000, 9_000)]
    );
}
