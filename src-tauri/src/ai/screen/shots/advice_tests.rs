use super::*;
use crate::ai::screen::{Sort, ALL};

fn thing(at: [f32; 4]) -> Thing {
    Thing {
        at: Area::of(at),
        sort: Sort::Panel,
        name: String::new(),
    }
}

fn click(at: u32, on: [f32; 4], changed: &[[f32; 4]]) -> Happening {
    Happening {
        at,
        on: Some(thing(on)),
        changed: changed.iter().map(|c| thing(*c)).collect(),
        done: at + 400,
    }
}

const BUTTON: [f32; 4] = [0.74, 0.87, 0.23, 0.09];

#[test]
fn a_click_and_its_result_that_lie_together_are_one_stay() {
    let all = [click(5_000, BUTTON, &[[0.7, 0.6, 0.25, 0.2]])];
    let stays = camera(&all, &ALL, 20_000);
    assert_eq!(stays.len(), 1);
    assert!(stays[0].from < 4_200 && stays[0].to > 6_500, "{stays:?}");
    assert!(stays[0].on.inside(&Area::of([0.69, 0.59, 0.29, 0.38])) > 0.99);
}

#[test]
fn a_result_far_away_is_travelled_to() {
    let all = [click(
        5_000,
        [0.02, 0.1, 0.18, 0.08],
        &[[0.6, 0.6, 0.35, 0.3]],
    )];
    let stays = camera(&all, &ALL, 20_000);
    assert_eq!(stays.len(), 2);
    assert_eq!(stays[0].to, stays[1].from, "it goes there directly");
    assert!(stays[1].on.x > 0.5);
}

#[test]
fn a_new_page_is_shown_whole() {
    let all = [click(
        5_000,
        [0.02, 0.1, 0.18, 0.08],
        &[[0.2, 0.0, 0.8, 1.0]],
    )];
    let stays = camera(&all, &ALL, 20_000);
    assert_eq!(stays.len(), 1);
    assert!(stays[0].to <= 5_200, "it is out again for the new page");
}

#[test]
fn stays_that_follow_soon_touch() {
    let all = [
        click(5_000, BUTTON, &[]),
        click(8_000, [0.86, 0.05, 0.1, 0.07], &[]),
    ];
    let stays = camera(&all, &ALL, 20_000);
    assert_eq!(stays.len(), 2);
    assert_eq!(stays[0].to, stays[1].from);
}

#[test]
fn steps_within_one_dialog_are_one_calm_stay() {
    let field = |y: f32| [0.34, y, 0.32, 0.05];
    let all = [
        click(5_000, field(0.27), &[]),
        click(7_000, field(0.37), &[]),
        click(9_000, field(0.47), &[]),
        click(11_500, [0.02, 0.1, 0.12, 0.05], &[]),
    ];
    let stays = camera(&all, &ALL, 20_000);
    assert_eq!(stays.len(), 2, "{stays:?}");
    assert!(stays[0].on.inside(&Area::of([0.33, 0.26, 0.34, 0.27])) > 0.99);
    assert_eq!(stays[0].to, stays[1].from);
}
