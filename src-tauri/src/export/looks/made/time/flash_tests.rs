use super::*;
use crate::edit::made::{patched, recipes};
use serde_json::json;

fn look(id: &str, at: (u32, u32), made: Made) -> Look {
    let on = made.on.look();
    let bare = json!({ "id": id, "look": on, "start_ms": at.0, "end_ms": at.1 });
    Look {
        made: Some(Box::new(made)),
        ..serde_json::from_value(bare).unwrap()
    }
}

fn flashing(formula: &str, tone: &str) -> Made {
    let part = json!({ "pixels": { "paint": "flash" } });
    let m = json!({ "come": 0, "go": 0, "flash": formula, "tones": [tone], "parts": [part] });
    patched(&Made::default(), &m).unwrap()
}

// How bright the film is in every frame, whichever of the looks it comes from.
fn film(looks: &[Look], all_ms: u32, fps: u32) -> Vec<(u32, f32)> {
    let guard = Guard::of(looks, all_ms, 1.78);
    let at = (0..all_ms * fps / 1000).map(|j| (j as u64 * 1000 / fps as u64) as u32);
    let now = |ms| {
        looks
            .iter()
            .map(|l| guard.now(l, ms, all_ms, 1.78))
            .fold(0.0, f32::max)
    };
    at.map(|ms| (ms, now(ms))).collect()
}

// When it got brighter and then darker again, each by a tenth or more.
fn flashes(film: &[(u32, f32)]) -> Vec<u32> {
    let (mut low, mut top, mut began, mut out) = (0.0f32, None::<f32>, 0, Vec::new());
    for &(ms, v) in film {
        match top {
            None if v >= low + 0.1 => (top, began) = (Some(v), ms),
            None => low = low.min(v),
            Some(t) if v <= t - 0.1 => {
                out.push(began);
                (low, top) = (v, None);
            }
            Some(t) => top = Some(t.max(v)),
        }
    }
    out
}

fn most_in_a_second(all: &[u32]) -> usize {
    let within = |from: &u32| {
        all.iter()
            .filter(|t| (*from..from + 1000).contains(t))
            .count()
    };
    all.iter().map(within).max().unwrap_or(0)
}

#[test]
fn never_more_than_three_flashes_in_a_second() {
    for formula in [
        "step(0.5, fract(t * 10))",
        "step(0.5, fract(t * 29))",
        "abs(sin(t * 40))",
        "0.5 + 0.5 * sin(t * 25)",
        "rand(frame)",
        "step(0.9, rand(frame, 3))",
    ] {
        for fps in [30, 60] {
            let looks = [look("a", (500, 5500), flashing(formula, "#ffffff"))];
            let all = flashes(&film(&looks, 6000, fps));
            assert!(all.len() >= 3, "{formula}: {all:?}");
            assert!(
                most_in_a_second(&all) <= MOST,
                "{formula} at {fps}: {all:?}"
            );
        }
    }
}

#[test]
fn a_calm_flash_is_left_as_it_is() {
    let looks = [look("a", (0, 1000), flashing("1 - k", "#ffffff"))];
    let guard = Guard::of(&looks, 1000, 1.78);
    assert_eq!(guard, Guard::default());
    assert!((guard.now(&looks[0], 0, 1000, 1.78) - 1.0).abs() < 1e-6);
}

// Two effects that flash in turn are one light to the eye.
#[test]
fn the_flashes_of_all_effects_are_counted_together() {
    let two = "step(0.5, fract(t * 2))";
    let make = |id: &str, from| look(id, (from, from + 3000), flashing(two, "#ffffff"));
    let looks = [make("a", 0), make("b", 125), make("c", 300)];
    assert!(most_in_a_second(&flashes(&film(&looks, 3500, 60))) <= MOST);
}

#[test]
fn red_flashes_are_softer() {
    let top = |tone: &str| {
        let looks = [look("a", (0, 500), flashing("1", tone))];
        film(&looks, 500, 60)
            .iter()
            .map(|v| v.1)
            .fold(0.0, f32::max)
    };
    assert_eq!((top("#ffffff"), top("#ff0000")), (1.0, 0.5));
    assert_eq!((top("#ff8a3c"), top("#e01b24")), (1.0, 0.5));
}

#[test]
fn every_ready_made_flash_is_safe_wherever_its_sliders_stand() {
    let all = recipes::ready().all.iter().filter(|r| r.made.flashes());
    for r in all {
        for end in [0.0f32, 0.5, 1.0] {
            let mut made = r.made.clone();
            for k in &mut made.knobs {
                k.at = k.from + (k.to - k.from) * end;
            }
            let secs = (r.secs * 1000.0) as u32;
            let each = |i: u32| look("a", (i * secs, (i + 1) * secs), made.clone());
            let looks: Vec<Look> = (0..4).map(each).collect();
            let all = flashes(&film(&looks, secs * 4, 60));
            assert!(
                most_in_a_second(&all) <= MOST,
                "{} at {end}: {all:?}",
                r.key
            );
        }
    }
}
