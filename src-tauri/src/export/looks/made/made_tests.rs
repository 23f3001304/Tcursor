use super::*;
use crate::edit::made::{patched, On};
use crate::export::looks::shaders::tests::sound;
use crate::export::looks::shaders::{fx_source, mesh_source};
use serde_json::{json, Map, Value};

pub(crate) fn holds(m: &Made) -> Result<(), String> {
    let all = drawn(m);
    assert_eq!(all.len(), m.parts.len());
    for d in all.iter() {
        let source = match d.sheets {
            Some(_) => mesh_source(MADE, Some(&d.own)),
            None => fx_source(MADE, Some(&d.own)),
        };
        sound(&m.name, &source.unwrap())?;
    }
    Ok(())
}

fn made(v: Value) -> Made {
    patched(&Made::default(), &v).unwrap()
}

// A part in which every key has a formula that asks for as much as it may.
fn busy(kind: &str, place: &str, seen: &str) -> Value {
    let full: Value = serde_json::from_str(include_str!("../../../edit/made/full.json")).unwrap();
    let late = [
        "red", "green", "blue", "gain", "lift", "tone", "paint", "glow", "show",
    ];
    let once = [
        "wide", "high", "turn_x", "turn_y", "turn_z", "move_x", "move_y", "move_z", "grow",
        "corner", "lit", "gloss", "shadow",
    ];
    let mut out = Map::new();
    for (k, v) in full["parts"][0][kind].as_object().unwrap() {
        let own = match k.as_str() {
            k if late.contains(&k) => seen.to_string(),
            k if kind == "sheets" && once.contains(&k) => "t * size + px".to_string(),
            _ if v.is_string() && v == "1" => place.to_string(),
            _ => {
                out.insert(k.clone(), v.clone());
                continue;
            }
        };
        out.insert(k.clone(), json!(own));
    }
    out.insert("with".into(), json!("a1 = u * t; b1 = a1 + bright"));
    Value::Object(out)
}

fn whole(on: On, kind: &str, part: Value) -> Made {
    made(json!({
        "on": on, "tones": ["#ff0000", "#00ff00"], "fps": 12,
        "knobs": [{ "key": "size" }, { "key": "Way_2" }],
        "parts": [{ kind: part }]
    }))
}

#[test]
fn every_kind_of_effect_becomes_a_sound_shader() {
    let sees = "red(u, v) + lum(u, v, 0.1) + word(u, v) + next(u, v, 0.02) \
        + ink_edge(u, v, 0.1) + ink_soft(u, v, 0.1) + ink_most(u, v, 0, 0) + ink_mean(u, v, 0, 0)";
    let (place, seen) = (
        format!("a1 + size * Way_2 + fbm(u, v) + {sees}"),
        format!("b1 + ink * red + {sees} + sin(blue)"),
    );
    let mut bad = Vec::new();
    for on in On::ALL {
        for words in [true, false] {
            for beyond in ["stretch", "mirror", "repeat", "nothing"] {
                let mut p = busy("pixels", &format!("{place} + near + edge + wx"), &seen);
                p["words"] = json!(words);
                p["beyond"] = json!(beyond);
                bad.extend(holds(&whole(on, "pixels", p)).err());
            }
        }
        for of in ["window", "picture", "next", "stills", "words", "tones"] {
            for under in ["picture", "next", "tone"] {
                let mut p = busy(
                    "sheets",
                    &format!("{place} + fx * r + i / n"),
                    &format!("{seen} + face + z"),
                );
                p["of"] = json!(of);
                p["under"] = json!(under);
                bad.extend(holds(&whole(on, "sheets", p)).err());
            }
        }
    }
    assert!(bad.is_empty(), "{} are not sound: {}", bad.len(), bad[0]);
}

#[test]
fn an_effect_with_nothing_in_it_is_sound_too() {
    for on in On::ALL {
        for kind in ["pixels", "sheets"] {
            assert_eq!(holds(&whole(on, kind, json!({}))), Ok(()));
        }
    }
}

#[test]
fn the_code_is_the_same_wherever_the_sliders_stand() {
    let of = |at: f32, tone: &str| {
        let m = made(json!({
            "knobs": [{ "key": "size", "at": at }], "tones": [tone],
            "parts": [{ "pixels": { "gain": "size" } }]
        }));
        drawn(&m)[0].own.key.clone()
    };
    assert_eq!(of(0.1, "#ff0000"), of(0.9, "#00ff00"));
}

#[test]
fn only_sheets_with_the_window_ask_for_its_picture() {
    let of = |on: On, of: &str| {
        let m = whole(on, "sheets", json!({ "of": of }));
        reads_window(&drawn(&m)[0].own)
    };
    assert!(of(On::Space, "window") && of(On::Picture, "stills"));
    assert!(!of(On::Space, "picture") && !of(On::Cut, "window"));
}

#[test]
fn a_part_that_looks_at_the_letters_gets_their_picture() {
    let asks = |part: Value| drawn(&whole(On::Picture, "pixels", part))[0].asks;
    assert!(asks(json!({"gain": "ink_soft(x, y, 0.1)"})));
    assert!(!asks(json!({"gain": "red(x, y)"})));
}
