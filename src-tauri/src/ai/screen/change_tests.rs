use super::*;
use crate::ai::screen::drawn::tool;

#[test]
fn a_new_row_changes_the_heading_and_the_rows_but_not_the_button() {
    let (a, b) = (tool(0, "Plan a swim"), tool(1, "Plan a swim"));
    let parts = change(&a.f, &b.f);
    let now = b.screen();
    let named: Vec<Thing> = parts.iter().map(|p| named(p, &now)).collect();
    assert!(
        named.iter().any(|t| t.name.contains("Long Sand")),
        "{named:?}"
    );
    let button = now.at(0.86, 0.91).unwrap().at;
    assert!(parts.iter().all(|p| p.meet(&button).size() == 0.0));
}

#[test]
fn a_button_that_changes_is_said_as_the_button() {
    let (a, b) = (tool(2, "Plan a swim"), tool(2, "Swim at six"));
    let parts = change(&a.f, &b.f);
    assert_eq!(parts.len(), 1, "{parts:?}");
    let t = named(&parts[0], &b.screen());
    assert_eq!((t.name.as_str(), t.sort), ("Swim at six", Sort::Panel));
}

#[test]
fn the_same_picture_twice_is_no_change() {
    let a = tool(1, "Plan a swim");
    assert!(change(&a.f, &a.f).is_empty());
}
