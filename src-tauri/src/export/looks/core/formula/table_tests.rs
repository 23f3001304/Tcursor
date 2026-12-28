use super::*;
use crate::edit::art::row::Row;
use serde_json::json;

fn rows() -> Vec<Row> {
    let rows = json!([
        ["a", 4, 1, 1],
        ["b", 10, 2, 5],
        ["c", 2, 3, 5],
        ["d", 4, 4, 0]
    ]);
    serde_json::from_value(rows).unwrap()
}

fn on(rows: &[Row]) -> Table<'_> {
    let size = [1600.0, 900.0];
    Table { rows, size }
}

fn at(text: &str) -> f32 {
    let f = Formula::drawing(text, &["i", "k"]).unwrap_or_else(|e| panic!("{text}: {e}"));
    f.reading(&[2.0, 0.5], on(&rows()))
}

#[test]
fn a_drawing_reads_its_table_by_row_and_column() {
    assert_eq!(at("val(1)"), 10.0);
    assert_eq!(at("val(i, 1) + val(1, 2)"), 8.0);
    assert_eq!(at("val(0.5) + val(1, 1.5)"), 7.0 + 3.5);
    assert_eq!(at("val(-3) + val(99)"), 8.0, "the ends hold");
    assert_eq!(at("rows * 100 + cols"), 403.0);
    assert_eq!(at("top(0) + low(0) + highest + lowest"), 22.0);
    assert_eq!(at("wide / high * 9"), 16.0);
    let none = Formula::drawing("val(1) + rows + top(0) + rank(3) + row_at(2)", &[]).unwrap();
    assert_eq!(none.reading(&[], on(&[])), 0.0);
}

#[test]
fn values_can_be_added_up_ranked_and_taken_apart_into_units() {
    assert_eq!(
        [0, 1, 2, 9].map(|r| at(&format!("upto({r})"))),
        [0.0, 4.0, 14.0, 20.0]
    );
    assert_eq!(at("upto(1.5)"), 9.0);
    // Equal ones keep their order, so that no two marks take the same place.
    assert_eq!(
        [0, 1, 2, 3].map(|r| at(&format!("rank({r})"))),
        [1.0, 0.0, 3.0, 2.0]
    );
    assert_eq!(
        [0, 1, 2, 3].map(|r| at(&format!("ahead({r})"))),
        [10.0, 0.0, 18.0, 14.0]
    );
    let unit = |i: i32| at(&format!("row_at({i})"));
    assert_eq!(
        [0, 3, 4, 13, 14, 15, 16, 19, 40].map(unit),
        [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 3.0]
    );
}

#[test]
fn a_soft_curve_meets_every_value_and_never_swings_past_one() {
    assert_eq!(
        [0, 1, 2, 3].map(|r| at(&format!("flow({r})"))),
        [4.0, 10.0, 2.0, 4.0]
    );
    for n in 0..=60 {
        let v = at(&format!("flow({})", n as f32 / 20.0));
        assert!((2.0..=10.0).contains(&v), "{n}: {v}");
        let flat = at(&format!("flow(1, {})", 1.0 + n as f32 / 60.0));
        assert!((2.0..=5.0).contains(&flat), "{n}: {flat}");
    }
}

#[test]
fn marks_set_off_one_after_the_other_and_all_arrive() {
    let way = |k: f32, place: f32| {
        let f = Formula::drawing("late(a, b)", &["a", "b"]).unwrap();
        f.reading(&[k, place], on(&[]))
    };
    assert_eq!(
        [way(0.0, 0.0), way(0.0, 1.0), way(1.0, 0.0), way(1.0, 1.0)],
        [0.0, 0.0, 1.0, 1.0]
    );
    assert!(way(0.4, 0.0) > 0.8 && way(0.4, 1.0) == 0.0);
}

#[test]
fn large_amounts_stay_as_they_are() {
    let f = Formula::drawing("v / 2", &["v"]).unwrap();
    assert_eq!(f.reading(&[1.4e9], on(&[])), 7e8);
}

#[test]
fn only_a_drawing_knows_a_table_and_its_own_steps_come_first() {
    for text in ["val(1)", "rows", "late(1, 0)"] {
        assert!(Formula::read(text, &["i"]).is_err(), "{text}");
        assert!(Formula::seeing(text, &["i"]).is_err(), "{text}");
    }
    assert_eq!(at("rows = 3; rank = 2; rows * rank"), 6.0);
}
