use super::*;
use crate::edit::look::Look;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::plan;
use crate::export::scene::Scene;
use crate::export::types::RectF;

const LEFT: [f32; 4] = [0.1, 0.3, 0.2, 0.2];
const RIGHT: [f32; 4] = [0.6, 0.3, 0.2, 0.2];

fn passes(all: &[(&str, [f32; 4])]) -> Vec<Box<U>> {
    let s = Scene {
        screen: panel(192.0, 108.0, 1536.0, 864.0, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    };
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    let look = |(i, (key, rect)): (usize, &(&str, [f32; 4]))| Look {
        id: format!("look{i}"),
        layer: i as u32,
        rect: Some(*rect),
        ..Given::look(key, 1000, 6000)
    };
    let looks: Vec<Look> = all.iter().enumerate().map(look).collect();
    let done = plan(&given.at(3500), &looks, false).expect("looks are on");
    done.steps.into_iter().map(|s| s.u).collect()
}

fn bright(u: &U) -> Vec<[f32; 4]> {
    let on = |i: &usize| u.0[row::LIFTS + i][0] > 0.0;
    let all = (0..CARDS).filter(on);
    all.map(|i| u.0[row::CARDS + i]).collect()
}

#[test]
fn it_gets_as_dark_as_the_strongest_wants_it_in_any_order() {
    for all in [[0.8, 0.6, 0.3], [0.3, 0.6, 0.8], [0.6, 0.8, 0.3]] {
        let mut light = Light::DAY;
        let left = all.map(|dark| 1.0 - dark * (1.0 - light.there(dark)));
        let left: f32 = left.iter().product();
        assert!((left - 0.2).abs() < 1e-5, "{all:?}: {left}");
    }
}

#[test]
fn one_look_alone_gives_all_of_its_darkness() {
    let mut light = Light::DAY;
    assert_eq!(light.there(0.7), 0.0);
    let one = passes(&[("fire", RIGHT)]);
    assert_eq!(one[0].0[row::CUR2][0], 0.0);
    assert!(bright(&one[0]).is_empty());
}

#[test]
fn nobody_darkens_what_somebody_else_keeps_bright() {
    let p = passes(&[("target", LEFT), ("fire", RIGHT)]);
    let (target, fire) = (&p[0], &p[1]);
    assert_eq!(bright(target), [fire.0[row::RECT]]);
    let [x, y, w, h] = target.0[row::RECT];
    assert_eq!(bright(fire), [[x - 12.0, y - 12.0, w + 12.0, h + 12.0]]);
    assert_eq!(target.0[row::CUR2][0], 0.0);
    assert!(fire.0[row::CUR2][0] > 0.2);
}

#[test]
fn looks_of_one_key_settle_it_among_themselves() {
    let p = passes(&[("fire", LEFT), ("fire", RIGHT)]);
    assert!(p.iter().all(|u| bright(u).is_empty()));
    assert!(p.iter().all(|u| u.0[row::CUR2][0] == 0.0));
}

#[test]
fn every_look_that_darkens_its_surroundings_says_so() {
    let keys = [
        "neon",
        "target",
        "fire",
        "hologram",
        "sticker",
        "lift",
        "soft-focus",
        "stage-light",
        "colour-pop",
    ];
    for key in keys {
        let other = if key == "fire" { "neon" } else { "fire" };
        let p = passes(&[(key, LEFT), (other, RIGHT)]);
        let less = p.iter().any(|u| u.0[row::CUR2][0] > 0.0);
        assert!(less, "{key}");
    }
}
