use super::*;
use crate::shoot::page::thing::Field;

const SIZE: [f32; 2] = [1280.0, 720.0];

fn t(name: &str, sort: Sort, at: [f32; 4]) -> Thing {
    Thing {
        name: name.into(),
        sort,
        at,
        ..Thing::default()
    }
}

fn page() -> Vec<Thing> {
    let mut all = vec![
        t("Start a plan", Sort::Button, [1100.0, 20.0, 110.0, 36.0]),
        t("Start a plan", Sort::Button, [100.0, 400.0, 180.0, 52.0]),
        t("Prices", Sort::Link, [600.0, 20.0, 50.0, 20.0]),
        t(
            "Prices that stay put",
            Sort::Heading,
            [100.0, 2400.0, 600.0, 60.0],
        ),
        t("Name", Sort::Field, [400.0, 300.0, 300.0, 40.0]),
        t("Name", Sort::Words, [400.0, 280.0, 60.0, 16.0]),
        t("Buy now", Sort::Button, [100.0, 2700.0, 100.0, 40.0]),
        t("Harvest in August", Sort::Part, [100.0, 500.0, 300.0, 40.0]),
    ];
    all[4].field = Some(Field {
        called: "Name | What is it called? | plan name".into(),
        ..Field::default()
    });
    all
}

fn find_on(what: &str, want: Want) -> Match {
    find(&page(), what, want, SIZE)
}

#[test]
fn a_name_is_found_the_way_people_say_it() {
    for (what, want, at) in [
        ("Prices", Want::Press, 2),
        ("the link Prices", Want::See, 2),
        ("Prices that stay put", Want::See, 3),
        ("the heading \"Prices that stay put\"", Want::See, 3),
        ("Name", Want::Fill, 4),
        ("the field Name", Want::Fill, 4),
        ("What is it called?", Want::Fill, 4),
        ("harvest", Want::See, 7),
        ("August harvest", Want::See, 7),
    ] {
        assert_eq!(find_on(what, want), Match::One(at), "{what}");
    }
}

#[test]
fn two_of_the_same_name_are_told_the_larger_first() {
    assert_eq!(
        find_on("Start a plan", Want::Press),
        Match::Several(vec![1, 0])
    );
}

#[test]
fn what_is_not_there_is_not_guessed() {
    for what in ["Export", "Start a war", "Prices", "", "the button"] {
        let m = find_on(what, Want::Fill);
        assert_eq!(m, Match::None, "{what}");
    }
    assert_eq!(find_on("Start the engine", Want::Press), Match::None);
}

#[test]
fn a_message_lists_what_can_be_seen() {
    let said = some(&page(), Want::Press, SIZE);
    assert_eq!(said, "\"Start a plan\", \"Prices\", \"Name\"");
}
