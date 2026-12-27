use super::*;
use crate::edit::words::patched;
use crate::edit::words::recipes::recipes;
use crate::export::looks::shaders::{fx_source, ink_source};
use serde_json::{json, Value};
use wgpu::naga;

fn words(v: Value) -> Words {
    patched(&Words::default(), &v).unwrap_or_else(|e| panic!("{v}: {e}"))
}

fn sound(source: &str) {
    let module = naga::front::wgsl::parse_str(source);
    let module = module.unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
    let (flags, caps) = (
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    let ok = naga::valid::Validator::new(flags, caps).validate(&module);
    ok.unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
}

fn all_sound(w: &Words) {
    let own = own(w).expect("formulas");
    if own.ink.is_some() {
        sound(&ink_source(Some(&own)));
    }
    if own.fx.is_some() {
        sound(&fx_source("text", Some(&own)).unwrap());
    }
}

#[test]
fn a_text_without_formulas_needs_no_shader_of_its_own() {
    assert!(own(&Words::default()).is_none());
    let moved = words(json!({"play": [{"y": "sin(t)"}], "ink": {"stuff": {"scale": 2}}}));
    assert!(own(&moved).is_none());
}

#[test]
fn every_part_can_be_a_formula() {
    let full: Value =
        serde_json::from_str(include_str!("../../../../../edit/words/full.json")).unwrap();
    let all = words(full);
    all_sound(&all);
    assert!(own(&all).unwrap().ink.is_some() && own(&all).unwrap().fx.is_some());
    all_sound(&words(json!({"warp": {"x": "sin(y)"}})));
    all_sound(&words(json!({"air": {"much": "near"}})));
    all_sound(&words(json!({"ink": {"stuff": {"bevel": 1}}})));
    all_sound(&words(json!({"accent": {"stuff": {"cover": "u"}}})));
}

#[test]
fn every_ready_made_texture_is_sound() {
    for t in &recipes().textures {
        all_sound(&words(json!({"ink": {"stuff": {"look": t.key}}})));
    }
}

#[test]
fn it_is_made_once_and_the_accent_has_its_own() {
    let w = words(json!({"warp": {"x": "sin(y * 3)"}}));
    assert!(Arc::ptr_eq(&own(&w).unwrap(), &own(&w).unwrap()));
    let w = words(json!({"accent": {"stuff": {"tone": "u"}}}));
    assert_eq!((which(&w, false), which(&w, true)), (0.0, 2.0));
    let w = words(json!({"ink": {"stuff": {"tone": "u"}}}));
    assert_eq!((which(&w, false), which(&w, true)), (1.0, 1.0));
}

// Without tones of its own the air takes those of the letters, and they are written into the shader.
#[test]
fn the_air_changes_colour_with_the_letters() {
    let of = |tone: &str| {
        let w = words(json!({"ink": {"tones": [tone]}, "air": {"much": "near"}}));
        own(&w).unwrap().fx.clone()
    };
    assert_ne!(of("#e8432e"), of("#17130f"));
}
