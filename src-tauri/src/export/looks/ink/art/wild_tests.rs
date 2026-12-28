use crate::edit::art::ready::graphics::graphics;
use crate::edit::art::{patched, Art, GRAPHIC};
use crate::edit::look::Look;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::plan;
use crate::export::scene::Scene;
use crate::export::types::RectF;
use serde_json::{json, Value};
use std::panic::{catch_unwind, AssertUnwindSafe};

// What an AI may write by mistake, or a formula may give for a moment.
const ODD: [f64; 12] = [
    0.0, -1.0, 1.0, 1e-7, 0.1, -40.0, 0.333_333, 168.9, 1e6, -1e6, 3.0, 2000.0,
];
const LINES: [&str; 6] = [
    "167 + i * 1.9",
    "900 - max(167 + i * 1.9, 0)",
    "-t * 100",
    "1 / (t - 2)",
    "sin(t * 9) * 500",
    "left - 1",
];

struct Dice(u64);

impl Dice {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % n.max(1)
    }
}

// Where the numbers and formulas of a drawing are.
fn numbers(v: &Value, at: &str, out: &mut Vec<String>) {
    match v {
        Value::Number(_) => out.push(at.to_string()),
        Value::Array(all) => {
            let each = all.iter().enumerate();
            each.for_each(|(i, v)| numbers(v, &format!("{at}/{i}"), out));
        }
        Value::Object(all) => {
            for (k, v) in all {
                let own = format!("{at}/{k}");
                let formula = ["x", "y", "w", "h", "size", "alpha", "scale", "round", "z"];
                if v.is_string() && formula.contains(&k.as_str()) {
                    out.push(own);
                } else {
                    numbers(v, &own, out);
                }
            }
        }
        _ => {}
    }
}

// Whether it was drawn, or refused for good reasons.
fn seen(art: &Value, ms: u32) -> Result<bool, String> {
    let Ok(art) = patched(&Art::default(), art) else {
        return Ok(false);
    };
    let mut k: Look = serde_json::from_value(json!({
        "id": "a", "look": GRAPHIC, "start_ms": 0, "end_ms": 6000
    }))
    .unwrap();
    k.art = Some(art.into());
    let s = Scene {
        screen: panel(32.0, 18.0, 256.0, 144.0, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    };
    let given = Given::new(&s, (320, 180), (1280, 720));
    let run = || {
        plan(&given.at(ms), &[k], false);
    };
    let done = catch_unwind(AssertUnwindSafe(run)).map(|_| true);
    done.map_err(|e| {
        let own = e.downcast_ref::<String>().cloned();
        own.or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}

// INVARIANT: whatever numbers a drawing has, drawing it never stops the program. ROUNDS makes it look longer.
#[test]
fn no_wild_number_stops_the_program() {
    let rounds = std::env::var("ROUNDS").map_or(2, |v| v.parse().unwrap());
    let mut dice = Dice(7);
    let mut bad: Vec<String> = Vec::new();
    let mut drawn = 0;
    for g in graphics() {
        let mut places = Vec::new();
        numbers(&g.art, "", &mut places);
        for _ in 0..rounds {
            let mut art = g.art.clone();
            let mut done = Vec::new();
            for _ in 0..1 + dice.next(3) {
                let at = &places[dice.next(places.len())];
                let new = match dice.next(4) {
                    0 => json!(LINES[dice.next(LINES.len())]),
                    _ => json!(ODD[dice.next(ODD.len())]),
                };
                done.push(format!("{at}={new}"));
                *art.pointer_mut(at).unwrap() = new;
            }
            let ms = [20, 900, 2500, 5900][dice.next(4)];
            match seen(&art, ms) {
                Ok(there) => drawn += there as usize,
                Err(e) => bad.push(format!("{} at {ms}: {}: {e}", g.key, done.join(" "))),
            }
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    assert!(drawn > graphics().len() / 2, "only {drawn} were drawn");
}

#[test]
fn a_piece_of_a_picture_as_large_as_its_box_is_drawn_in_every_copy() {
    let strips = json!({"size": [1600, 900], "parts": [{
        "id": "hill", "kind": "picture", "asset": "@photo-bay-dawn", "clip": true,
        "x": "i * 10", "y": "max(167 + i * 1.9, 0)", "w": 10.6, "h": "900 - max(167 + i * 1.9, 0)",
        "many": {"n": 80, "lay": "still"},
        "see": {"x": "i * 10 / 1600", "y": "max(167 + i * 1.9, 0) / 900", "w": 0.006625, "h": "1 - max(167 + i * 1.9, 0) / 900"}
    }]});
    assert_eq!(seen(&strips, 3000), Ok(true));
}
