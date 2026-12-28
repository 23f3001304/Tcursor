use super::*;
use crate::edit::art::{patched, Art};
use crate::edit::look::Look;
use crate::export::gpu::frame::Pixels;
use crate::export::gpu::stage::{panel, shot, solid, Stage};
use crate::export::looks::catalog::{catalog, Entry, Place};
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::plan;
use serde_json::json;

const OUT: (u32, u32) = (320, 180);
const FROM: u32 = 1000;

fn stripes(w: u32, h: u32) -> Vec<u8> {
    let px = |i: u32| {
        let (x, y) = (i % w, i / w);
        let on = (x / 12 + y / 12) % 2 == 0;
        let v = if on { 225 } else { 60 };
        [v, (x * 255 / w) as u8, (y * 255 / h) as u8, 255]
    };
    (0..w * h).flat_map(px).collect()
}

fn stage() -> Stage {
    let mut s = Stage::new(
        OUT.0,
        OUT.1,
        [120, 90, 60, 255],
        (stripes(256, 144), 256, 144),
    );
    s.scene.screen = panel(32.0, 18.0, 256.0, 144.0, 1.0);
    s.scene.screen.radius = 6.0;
    s
}

fn drawn(e: &mut GpuEngine, s: &Stage, looks: &[Look], out_ms: u32) -> Vec<u8> {
    let given = Given::new(&s.scene, OUT, (256, 144));
    let plan = plan(&given.at(out_ms), looks, false);
    let mut f = s.frame();
    if let Some(plan) = &plan {
        f.looks = Some(LooksIn {
            plan,
            on_window: &[],
            after: &[],
            stills: &[],
            shapes: &[],
            cuts: &[],
        });
    }
    shot(e, &f, Pixels::Bgra)
}

fn apart(a: &[u8], b: &[u8]) -> f32 {
    let sum: u64 = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u64).sum();
    sum as f32 / a.len() as f32
}

// Every look of these places: it can be drawn, it does something, and it comes and goes unseen.
fn come_and_go(places: &[Place]) {
    let s = stage();
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        eprintln!("no graphics card here: nothing to draw on");
        return;
    };
    let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
    let mut bad = Vec::new();
    let here = |x: &&Entry| places.contains(&x.place);
    for x in catalog().looks.iter().filter(here) {
        let len = (x.secs * 1000.0) as u32;
        let look = Given::look(&x.key, FROM, FROM + len);
        let mut at = |ms: u32| apart(&drawn(&mut e, &s, std::slice::from_ref(&look), ms), &plain);
        let best = at(FROM + (x.best_secs() * 1000.0) as u32);
        let (first, last) = (at(FROM), at(FROM + len - 1));
        if best < 0.15 {
            bad.push(format!("{}: nothing to see ({best:.2})", x.key));
        }
        if first > 1.5 || last > 1.5 {
            bad.push(format!(
                "{}: jumps in ({first:.2}) or out ({last:.2})",
                x.key
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn looks_that_move_the_window_come_and_go_without_a_jump() {
    come_and_go(&[Place::Depth]);
}

#[test]
fn looks_that_point_something_out_come_and_go_without_a_jump() {
    come_and_go(&[Place::Point, Place::Blur]);
}

#[test]
fn looks_for_clicks_come_and_go_without_a_jump() {
    come_and_go(&[Place::Click]);
}

#[test]
fn light_and_words_come_and_go_without_a_jump() {
    come_and_go(&[Place::Light, Place::Words]);
}

#[test]
fn the_same_moment_is_the_same_picture_whatever_was_drawn_before() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let mix = |keys: &[&str]| -> Vec<Look> {
        let on = |k: &&str| Given::look(k, FROM, FROM + 5000);
        keys.iter().map(on).collect()
    };
    let (a, b) = (
        mix(&["tilt", "circle", "sunlight"]),
        mix(&["cloth", "rain-on-glass"]),
    );
    let first = drawn(&mut e, &s, &a, 3000);
    let other = drawn(&mut e, &s, &b, 3000);
    assert!(apart(&first, &other) > 1.0);
    // Windows' software renderer rounds a few values differently every time, also when nothing
    // was drawn in between. Something left over from the other looks would change far more.
    let again = drawn(&mut e, &s, &a, 3000);
    let off: Vec<u8> = first
        .iter()
        .zip(&again)
        .map(|(a, b)| a.abs_diff(*b))
        .filter(|d| *d > 0)
        .collect();
    let most = off.iter().max().copied().unwrap_or(0);
    assert!(
        off.len() <= 20 && most <= 4,
        "{} values differ, by up to {most}",
        off.len()
    );
}

// The mean of a small square, for each colour.
fn spot(px: &[u8], x: u32, y: u32) -> [f32; 3] {
    let of = |c: usize| {
        let all = (0..64).map(|i| ((y + i / 8) * OUT.0 + x + i % 8) as usize * 4 + c);
        all.map(|i| px[i] as f32).sum::<f32>() / 64.0
    };
    [of(0), of(1), of(2)]
}

#[test]
fn a_shape_inside_another_one_leaves_its_wallpaper_behind() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let wall = [120.0, 90.0, 60.0];
    let looks: Vec<Look> = ["globe", "curved-screen"]
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let mut l = Given::look(k, FROM, FROM + 6000);
            (l.id, l.layer) = (format!("look{i}"), i as u32);
            l
        })
        .collect();
    let px = drawn(&mut e, &s, &looks, FROM + 3000);
    for (x, y) in [(44, 26), (44, 140), (262, 26)] {
        let got = spot(&px, x, y);
        let off = (0..3).map(|c| (got[c] - wall[c]).abs()).fold(0.0, f32::max);
        assert!(off < 3.0, "at {x},{y}: {got:?} is not the wallpaper");
    }
    let mid = spot(&px, 156, 86);
    assert!((mid[0] - wall[0]).abs() > 12.0 || (mid[2] - wall[2]).abs() > 12.0);
}

#[test]
fn two_looks_are_as_dark_as_the_darker_one_and_keep_each_others_part() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let of = |key: &str, x: f32, layer: u32| Look {
        id: key.to_string(),
        layer,
        rect: Some([x, 0.4, 0.2, 0.2]),
        ..Given::look(key, FROM, FROM + 5000)
    };
    let mut sum = |looks: &[Look], x: u32, y: u32| -> f32 {
        let px = drawn(&mut e, &s, looks, FROM + 2500);
        spot(&px, x, y).iter().sum()
    };
    let (target, fire) = (of("target", 0.1, 0), of("fire", 0.7, 1));
    for both in [
        [target.clone(), fire.clone()],
        [
            Look {
                layer: 1,
                ..target.clone()
            },
            Look {
                layer: 0,
                ..fire.clone()
            },
        ],
    ] {
        let far = [&target, &fire].map(|l| sum(std::slice::from_ref(l), 156, 146));
        let dark = far[0].min(far[1]);
        let got = sum(&both, 156, 146);
        assert!(
            (got - dark).abs() < dark * 0.25,
            "{got} is not {dark} of {far:?}"
        );
        let alone = sum(std::slice::from_ref(&fire), 232, 88);
        let kept = sum(&both, 232, 88);
        assert!((kept - alone).abs() < alone * 0.08, "{kept} is not {alone}");
    }
}

#[test]
fn nobody_sees_the_window_of_a_scene_without_one() {
    let mut s = stage();
    s.scene.screen.alpha = 0.0;
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        return;
    };
    let wall = solid(OUT.0, OUT.1, [120, 90, 60, 255]);
    let looks = [
        Given::look("tilt", FROM, 6000),
        Given::look("circle", FROM, 6000),
    ];
    assert!(apart(&drawn(&mut e, &s, &looks, 3000), &wall) < 0.5);
}

#[test]
fn the_window_is_drawn_twice_its_size_unless_that_is_too_much() {
    assert_eq!(window_dims((1920, 1080), 0), (3840, 2160));
    assert_eq!(window_dims((2560, 1440), 0), (2560, 1440));
    assert_eq!(window_dims((1920, 1080), 2), (1920, 1080));
    assert_eq!(window_dims((8192, 4096), 0), (4096, 2048));
    assert_eq!(window_dims((0, 0), 0), (2, 2));
}

#[path = "ready_tests.rs"]
mod ready;

#[test]
fn nothing_shows_through_a_full_page_that_moves() {
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        return;
    };
    let art = json!({"behind": {"tone": "#381016", "much": 1}, "view": [{"at": 0, "drift": 0.01}],
        "parts": [{"kind": "box", "x": "400 * t", "y": 300, "w": 300, "h": 300, "fill": "accent"}]});
    let mut look = Given::look("graphic", FROM, FROM + 4000);
    look.art = Some(Box::new(patched(&Art::default(), &art).unwrap()));
    let dark = Stage::new(
        OUT.0,
        OUT.1,
        [0, 0, 0, 255],
        (vec![0; 256 * 144 * 4], 256, 144),
    );
    let over = |e: &mut GpuEngine, s: &Stage| drawn(e, s, std::slice::from_ref(&look), FROM + 1500);
    let [bright, dark] = [&stage(), &dark].map(|s| over(&mut e, s));
    assert_eq!(apart(&bright, &dark), 0.0);
}
