use super::*;
use crate::edit::look::Look;
use crate::edit::object::Only;
use crate::export::gpu::stage::panel;
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::{plan, Plan};
use crate::export::scene::Scene;
use crate::export::types::RectF;

fn objects() -> Vec<Known> {
    let of = |id: &str, of| Known {
        object: Object {
            id: id.into(),
            of,
            ..Object::default()
        },
        around: [0.25, 0.25, 0.5, 0.5],
    };
    vec![of("card", Of::Screen), of("me", Of::Cam)]
}

fn drawn(all: &[(&str, Option<(&str, bool)>)]) -> Option<Plan> {
    let scene = Scene {
        screen: panel(192.0, 108.0, 1536.0, 864.0, 1.0),
        camera: panel(1500.0, 700.0, 300.0, 300.0, 1.0),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    };
    let mut given = Given::new(&scene, (1920, 1080), (1280, 720));
    (given.webcam, given.known) = (true, objects());
    let looks = all.iter().enumerate().map(|(i, (key, only))| {
        let mut l = Given::look(key, 1000, 6000);
        (l.id, l.layer) = (format!("look{i}"), i as u32);
        l.only = only.map(|(object, rest)| Only {
            object: object.into(),
            rest,
            ..Only::default()
        });
        l
    });
    plan(&given.at(3000), &looks.collect::<Vec<Look>>(), false)
}

fn names(p: &Plan) -> Vec<&'static str> {
    let name = |d: &Draw| match d {
        Draw::Fx { fx, .. } => *fx,
        Draw::Mesh { mesh, .. } => *mesh,
        Draw::Scene => "scene",
        Draw::Join => "join",
        Draw::Camera => "camera",
        Draw::Hand => "hand",
        Draw::Keep => "keep",
        Draw::Aside { .. } => "aside",
        Draw::Only { rest: true, .. } => "rest",
        Draw::Only { .. } => "only",
    };
    p.steps.iter().map(|s| name(&s.draw)).collect()
}

#[test]
fn looks_for_the_same_object_are_drawn_as_one() {
    let card = Some(("card", false));
    let p = drawn(&[("sunlight", card), ("glow", card), ("film", None)]).unwrap();
    assert_eq!(p.shapes.len(), 1);
    let all = names(&p);
    let at = |n: &str| all.iter().position(|v| *v == n).unwrap();
    assert_eq!(all.iter().filter(|n| **n == "only").count(), 1, "{all:?}");
    assert!(at("aside") < at("sunlight") && at("glow") < at("only") && at("only") < at("film"));
}

// A blur around an object must not find its colours.
#[test]
fn an_effect_around_an_object_is_drawn_on_a_picture_without_it() {
    let out = |key: &str, rest: bool| {
        let p = drawn(&[(key, Some(("card", rest)))]).unwrap();
        let mut all = p.steps.iter();
        all.find_map(|s| match s.draw {
            Draw::Aside { out } => Some(out),
            _ => None,
        })
    };
    assert_eq!(out("glow", true), Some(Out::OfPicture(0)));
    assert_eq!(out("glow", false), Some(Out::Nothing));
    assert_eq!(out("tilt", true), Some(Out::OfWindow(0)));
}

#[test]
fn a_look_for_the_webcam_waits_for_it() {
    let p = drawn(&[("circle", Some(("me", true)))]).unwrap();
    let all = names(&p);
    let at = |n: &str| all.iter().position(|v| *v == n).unwrap();
    assert!(
        at("camera") < at("drawn") && at("drawn") < at("rest"),
        "{all:?}"
    );
}

#[test]
fn nobody_in_the_webcam_can_move_the_window_alone() {
    assert!(drawn(&[("tilt", Some(("me", false)))]).is_none());
    let all = names(&drawn(&[("tilt", Some(("me", true)))]).unwrap());
    assert_eq!(all, names(&drawn(&[("tilt", None)]).unwrap()));
}

#[test]
fn a_window_that_moves_for_everybody_moves_first() {
    let p = drawn(&[("globe", Some(("card", false))), ("tilt", None)]).unwrap();
    let all = names(&p);
    let at = |n: &str| all.iter().position(|v| *v == n).unwrap();
    assert!(
        at("scene") < at("aside") && at("aside") < at("globe") && at("globe") < at("only"),
        "{all:?}"
    );
    let plain = drawn(&[("tilt", None)]).unwrap();
    let inv = |p: &Plan| p.steps.last().unwrap().u.0[row::INV];
    assert_eq!(
        inv(&p),
        inv(&plain),
        "what follows is drawn where the window is for everybody"
    );
}

#[test]
fn a_look_that_draws_nothing_leaves_nothing_behind() {
    let p = drawn(&[("tilt", None), ("motion-blur", Some(("card", false)))]).unwrap();
    let all = names(&p);
    let (a, b) = (
        all.iter().filter(|n| **n == "aside").count(),
        all.iter().filter(|n| **n == "only").count(),
    );
    assert_eq!(a, b, "{all:?}");
}
