use super::*;
use crate::edit::words::motion::Step;
use crate::edit::words::{patched, Words};
use serde_json::json;
use std::collections::HashSet;

fn made(patch: Value) -> Words {
    patched(&Words::default(), &patch).unwrap_or_else(|e| panic!("{patch}: {e}"))
}

#[test]
fn every_recipe_can_be_used_and_has_a_name_of_its_own() {
    let r = recipes();
    for all in [&r.styles, &r.motions, &r.texts] {
        let keys: HashSet<&str> = all.iter().map(|r| r.key.as_str()).collect();
        let names: HashSet<&str> = all.iter().map(|r| r.name.as_str()).collect();
        assert_eq!((keys.len(), names.len()), (all.len(), all.len()));
        assert!(all.iter().all(|r| !r.say.is_empty()));
    }
    for q in r.motions.iter().chain(&r.texts) {
        assert!(q.secs > 0.5, "{}", q.key);
        assert!(r.groups.iter().any(|g| g.key == q.group), "{}", q.key);
    }
    r.styles
        .iter()
        .for_each(|q| drop(made(json!({"style": q.key}))));
    r.motions
        .iter()
        .for_each(|q| drop(made(json!({"motion": q.key}))));
    for q in &r.texts {
        let w = made(json!({"like": q.key}));
        assert!(!w.text.is_empty(), "{}", q.key);
        let own = !w.steps.is_empty() || !w.play.is_empty();
        assert!(own || !w.motion.is_empty(), "{} stands still", q.key);
        assert!(q.best.is_none_or(|b| b > 0.0 && b < 1.0), "{}", q.key);
    }
}

#[test]
fn nothing_in_a_recipe_is_cut_down_when_it_is_used() {
    let same = |r: &Recipe| {
        let w = made(r.words.clone());
        for (key, given) in r.words.as_object().unwrap() {
            if ["style", "motion", "text"].contains(&key.as_str()) {
                continue;
            }
            let plain: Words = serde_json::from_value(json!({ key: given })).unwrap();
            let [a, b] = [&plain, &w].map(|w| serde_json::to_value(w).unwrap()[key].clone());
            if key != "ink" && key != "face" {
                assert_eq!(a, b, "{}: {key}", r.key);
            }
        }
    };
    let r = recipes();
    let all = r.styles.iter().chain(&r.motions).chain(&r.texts);
    all.for_each(same);
}

#[test]
fn a_motion_has_come_in_before_it_leaves() {
    for m in &recipes().motions {
        let w = made(json!({"motion": m.key}));
        let long = |end: bool| {
            let of = w.steps.iter().filter(|s| s.end == end);
            of.map(|s: &Step| s.at + s.secs + s.spread)
                .fold(0.0, f32::max)
        };
        let still = m.secs - long(false) - long(true);
        assert!(still >= 0.8, "{} rests only {still} s", m.key);
    }
}
