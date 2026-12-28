use crate::edit::look::Look;
use crate::edit::object::{Object, Of};
use crate::export::gpu::engine::GpuEngine;
use crate::export::gpu::frame::{Form, FrameEngine, FrameIn, LooksIn, Pixels, ShapeIn};
use crate::export::gpu::stage::{panel, shot, solid, Stage};
use crate::export::looks::catalog::{catalog, Place};
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::only::Known;
use crate::export::looks::plan::{plan, Plan};
use crate::export::looks::story::gear;
use serde_json::{json, Value};
use std::sync::Arc;

const OUT: (u32, u32) = (640, 360);
const FILM: (u32, u32) = (512, 288);
const FROM: u32 = 1000;
const BOX: [f32; 4] = [0.25, 0.25, 0.25, 0.375];
const GREEN: [u8; 4] = [40, 220, 40, 255];

// A grey recording with a green box on it: the object. The wallpaper is a dull red.
fn film() -> Vec<u8> {
    let mut px = solid(FILM.0, FILM.1, [150, 150, 150, 255]);
    for y in 72..180 {
        for x in 128..256 {
            let i = (y * FILM.0 + x) as usize * 4;
            px[i..i + 4].copy_from_slice(&GREEN);
        }
    }
    px
}

fn stage() -> Stage {
    let mut s = Stage::new(OUT.0, OUT.1, [60, 60, 110, 255], (film(), FILM.0, FILM.1));
    s.scene.screen = panel(64.0, 36.0, 512.0, 288.0, 1.0);
    s
}

fn object(id: &str, of: Of) -> Known {
    let object = Object {
        id: id.into(),
        of,
        rect: Some(BOX),
        end_ms: 10_000,
        ..Object::default()
    };
    Known {
        object,
        around: BOX,
    }
}

fn black(only: Value) -> Look {
    let made =
        json!({"on": "picture", "come": 0.0, "go": 0.0, "parts": [{"pixels": {"gain": "0"}}]});
    let look = json!({"id": "dark", "look": "made-picture", "start_ms": FROM, "end_ms": 9000, "made": made, "only": only, "layer": 9});
    serde_json::from_value(look).expect("a look")
}

fn planned(s: &Stage, looks: &[Look], ms: u32, before: bool) -> Option<Plan> {
    let mut given = Given::new(&s.scene, OUT, FILM);
    given.webcam = s.webcam.is_some();
    given.known = vec![object("o1", Of::Screen), object("o2", Of::Cam)];
    plan(&given.at(ms), looks, before)
}

fn the_box() -> Option<ShapeIn> {
    let form = Form::Box {
        rect: BOX,
        round: 0.0,
    };
    Some(ShapeIn { form, there: 1.0 })
}

fn with<T>(s: &Stage, plan: &Plan, shape: Option<ShapeIn>, f: impl FnOnce(&FrameIn) -> T) -> T {
    let shapes: Vec<_> = plan.shapes.iter().map(|_| shape.clone()).collect();
    let cuts: Vec<_> = plan.cuts.iter().map(|_| shape.clone()).collect();
    let mut frame = s.frame();
    frame.looks = Some(LooksIn {
        plan,
        on_window: &[],
        after: &[],
        stills: &[],
        shapes: &shapes,
        cuts: &cuts,
    });
    f(&frame)
}

fn drawn(e: &mut GpuEngine, s: &Stage, looks: &[Look], ms: u32) -> Vec<u8> {
    match planned(s, looks, ms, false) {
        Some(p) => with(s, &p, the_box(), |f| shot(e, f, Pixels::Bgra)),
        None => shot(e, &s.frame(), Pixels::Bgra),
    }
}

fn at(px: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * OUT.0 + x) * 4) as usize;
    [px[i], px[i + 1], px[i + 2]]
}

fn is_green(p: &[u8]) -> bool {
    p[1] as i32 > p[0] as i32 + 50 && p[1] as i32 > p[2] as i32 + 50
}

// Also in the shade or through a haze.
fn is_greenish(p: &[u8]) -> bool {
    p[1] as i32 > p[0].max(p[2]) as i32 + 4
}

fn greens(px: &[u8]) -> usize {
    px.chunks_exact(4).filter(|p| is_green(p)).count()
}

// The picture is worked on with more than eight bits, so a point can come out one step beside.
fn same(a: &[u8], b: &[u8], x: u32, y: u32) -> bool {
    let (a, b) = (at(a, x, y), at(b, x, y));
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1)
}

fn is_dark(p: [u8; 3]) -> bool {
    p.iter().all(|v| *v < 12)
}

#[test]
fn an_effect_stays_inside_its_object_or_outside_of_it() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
    let (inside, outside) = ((256, 160), (420, 160));
    let one = drawn(&mut e, &s, &[black(json!({"object": "o1"}))], 3000);
    assert!(is_dark(at(&one, inside.0, inside.1)));
    assert!(same(&one, &plain, outside.0, outside.1));
    let rest = json!({"object": "o1", "rest": true});
    let rest = drawn(&mut e, &s, &[black(rest)], 3000);
    assert!(is_dark(at(&rest, outside.0, outside.1)) && is_dark(at(&rest, 10, 10)));
    assert!(same(&rest, &plain, inside.0, inside.1));
}

#[test]
fn an_object_that_is_not_there_has_no_inside() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let mut of = |only: Value| {
        let p = planned(&s, &[black(only)], 3000, false).unwrap();
        with(&s, &p, None, |f| shot(&mut e, f, Pixels::Bgra))
    };
    let one = of(json!({"object": "o1"}));
    let rest = of(json!({"object": "o1", "rest": true}));
    assert!(greens(&one) > 10_000 && greens(&rest) == 0);
}

#[test]
fn soft_and_grow_reach_over_the_edge() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    // The right edge of the object is at 320. Ten pixels here are 37.5 in a picture 1080 high.
    let mut of = |only: Value| at(&drawn(&mut e, &s, &[black(only)], 3000), 328, 160)[0];
    assert!(of(json!({"object": "o1"})) > 120);
    assert!(of(json!({"object": "o1", "grow": 60.0})) < 12);
    let soft = of(json!({"object": "o1", "soft": 120.0}));
    assert!((20..140).contains(&soft), "{soft}");
}

#[test]
fn an_effect_around_an_object_ends_somewhere() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
    let near = json!({"object": "o1", "rest": true, "reach": 150.0});
    let got = drawn(&mut e, &s, &[black(near)], 3000);
    // The right edge of the object is at 320, and 150 are 40 pixels here.
    let light = |x: u32| at(&got, x, 160)[0];
    assert!(light(323) < 60, "{}", light(323));
    assert!((60..145).contains(&light(338)), "{}", light(338));
    assert!(same(&got, &plain, 370, 160) && same(&got, &plain, 256, 160));
}

#[test]
fn a_blur_around_an_object_has_nothing_of_its_colour() {
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        return;
    };
    let mut s = stage();
    let mut soft = black(json!({"object": "o1", "rest": true}));
    let made =
        json!({"on": "picture", "come": 0.0, "go": 0.0, "parts": [{"pixels": {"blur": "0.03"}}]});
    soft.made = serde_json::from_value(made).unwrap();
    // Twice, with other work in between: a picture is used again, and nothing of the last one may be left in it.
    let first = drawn(&mut e, &s, &[soft.clone()], FROM + 2000);
    drawn(
        &mut e,
        &s,
        &[black(json!({"object": "o1", "soft": 60, "grow": 40}))],
        FROM + 2000,
    );
    let px = drawn(&mut e, &s, &[soft.clone()], FROM + 2000);
    assert!(first == px);
    let (l, t, r, b) = (192, 108, 320, 216);
    let out = |x: u32, y: u32| x + 3 < l || x > r + 2 || y + 3 < t || y > b + 2;
    let all = (0..OUT.0 * OUT.1).map(|i| (i % OUT.0, i / OUT.0));
    let stray = all.filter(|(x, y)| out(*x, *y) && is_greenish(&at(&px, *x, *y)));
    assert_eq!(stray.count(), 0);
    assert!(is_green(&at(&px, 256, 160)) && is_green(&at(&px, l + 2, t + 2)));

    // The panel lies over a part of the object, and that part of the panel is still there.
    s.webcam(&solid(320, 180, [200, 60, 30, 255]), 320, 180);
    s.scene.camera = panel(250.0, 130.0, 80.0, 80.0, 1.0);
    let px = drawn(&mut e, &s, &[soft], FROM + 2000);
    let [b, g, r] = at(&px, 290, 170);
    assert!(b > 170 && g < 90 && r < 60, "{b} {g} {r}");
}

#[test]
fn a_sheet_of_points_does_what_a_box_does() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let (w, h) = (256u32, 144u32);
    let inside = |i: u32| (64..128).contains(&(i % w)) && (36..90).contains(&(i / w));
    let px = (0..w * h)
        .map(|i| if inside(i) { 255 } else { 0 })
        .collect();
    let sheet = |key| {
        let form = Form::Sheet {
            key: (key, 0),
            size: (w, h),
            px: Arc::new(Clone::clone(&px)),
        };
        Some(ShapeIn { form, there: 1.0 })
    };
    let look = black(json!({"object": "o1"}));
    let p = planned(&s, &[look], 3000, false).unwrap();
    // More of them than are kept, each with textures of its own or of an older one.
    for key in 0..20 {
        let got = with(&s, &p, sheet(key), |f| shot(&mut e, f, Pixels::Bgra));
        assert!(greens(&got) < 700, "{key}: {}", greens(&got));
        assert!(!is_dark(at(&got, 420, 160)) && !is_dark(at(&got, 180, 160)));
    }
}

#[test]
fn the_shape_goes_wherever_the_window_goes() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let mut bad = Vec::new();
    let moves = |k: &str| {
        gear(k).is_some_and(|g| !g.mesh.is_empty()) || ["tilt", "close-up", "lift"].contains(&k)
    };
    let places = [Place::Depth, Place::Click];
    for x in catalog()
        .looks
        .iter()
        .filter(|x| places.contains(&x.place) && moves(&x.key))
    {
        let len = (x.secs * 1000.0) as u32;
        let look = Given::look(&x.key, FROM, FROM + len);
        for part in [0.1, 0.35, 0.6] {
            let ms = FROM + (len as f32 * part) as u32;
            let plain = drawn(&mut e, &s, std::slice::from_ref(&look), ms);
            let both = [look.clone(), black(json!({"object": "o1", "grow": 3.0}))];
            let got = drawn(&mut e, &s, &both, ms);
            let (was, left) = (greens(&plain), greens(&got));
            let wrong = plain
                .chunks_exact(4)
                .zip(got.chunks_exact(4))
                .filter(|(a, b)| !is_greenish(a) && a[0].abs_diff(b[0]) > 60);
            let wrong = wrong.count();
            if left * 25 > was + 400 || wrong * 6 > was + 1200 {
                bad.push(format!(
                    "{} at {part}: {left} of {was} left, {wrong} too many",
                    x.key
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[path = "shapes_moves_tests.rs"]
mod moves;
