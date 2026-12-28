use super::*;
use crate::ai::director::ops::build::{build, Facts};
use crate::edit::art::{self, Art};
use crate::edit::made::{self, Made};
use crate::edit::ops::api::EditOp;
use crate::edit::words::{self, Words};
use serde_json::Value;

fn examples(about: &str) -> Vec<Value> {
    let lines = part(about).unwrap().lines().filter(|l| l.starts_with('{'));
    lines
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}")))
        .collect()
}

#[test]
fn every_example_works_as_it_is_written() {
    for about in ["text", "movement", "marks", "texture"] {
        let all = examples(about);
        assert!(all.len() > 3, "{about}");
        for v in all {
            words::patched(&Words::default(), &v).unwrap_or_else(|e| panic!("{about}: {v}: {e}"));
        }
    }
    let all = examples("effects");
    assert!(all.len() > 3);
    for v in all {
        let m = made::patched(&Made::default(), &v).unwrap_or_else(|e| panic!("{v}: {e}"));
        assert!(!m.parts.is_empty() && !m.name.is_empty());
    }
}

#[test]
fn every_drawing_in_the_guide_can_be_drawn() {
    for about in ["graphics", "charts", "drawing", "space"] {
        let all = examples(about);
        assert!(all.len() > 1, "{about}");
        for v in all {
            let a =
                art::patched(&Art::default(), &v).unwrap_or_else(|e| panic!("{about}: {v}: {e}"));
            assert!(!a.parts.is_empty() && !a.say.is_empty(), "{about}: {v}");
        }
    }
    let text = part("graphics").unwrap();
    for g in art::ready::graphics::graphics() {
        assert!(text.contains(&g.key), "{}", g.key);
    }
}

#[test]
fn every_op_about_objects_is_taken() {
    let (mut w, _) = crate::ai::director::fixture::workspace();
    for _ in 0..3 {
        let with = Default::default();
        crate::edit::ops::api::apply(&mut w.draft, EditOp::AddObject { with });
    }
    let all = examples("objects");
    assert!(all.len() > 5);
    for v in all {
        let facts = Facts {
            doc: &w.draft,
            dur_ms: w.take.dur_ms,
            has_webcam: true,
            shot: None,
        };
        let ops = build(&v, &facts).unwrap_or_else(|e| panic!("{v}: {e}"));
        let made = w
            .edit(ops)
            .unwrap_or_else(|| panic!("{v}: nothing came of it"));
        assert!(!made.is_empty());
    }
    let looks = &w.draft.looks;
    assert_eq!(looks.iter().filter(|k| k.only.is_some()).count(), 5);
    assert_eq!(w.draft.effects[0].object.as_deref(), Some("o1"));
}

#[test]
fn every_part_can_be_paid_for_and_keeps_the_house_rules() {
    for about in TOPICS {
        let text = part(about).unwrap();
        assert!(
            text.is_ascii() && text.len() < 6_500,
            "{about}: {}",
            text.len()
        );
        assert!(text.starts_with(&format!("# {about}")));
    }
    assert!(part("nothing").is_none());
}

// The names are written by hand in the guide, so a new or a renamed one must be noticed here.
#[test]
fn every_function_and_every_name_is_explained() {
    use crate::export::looks::core::formula::fun::{FUNS, PICTURE};
    let text = part("formulas").unwrap();
    let same = ["atan2", "lerp"];
    for (name, ..) in FUNS.iter().chain(&PICTURE) {
        let known = same.contains(name) || text.contains(&format!("{name}("));
        assert!(known || text.contains(&format!("{name},")), "{name}");
    }
    let text = part("effects").unwrap();
    for name in made::names::EVERY.iter().chain(&made::names::POINT) {
        assert!(text.contains(&format!("`{name}`")), "{name}");
    }
    let [movement, marks] = ["movement", "marks"].map(|a| part(a).unwrap());
    for name in words::own::PLAY {
        assert!(movement.contains(&format!("`{name}`")), "{name}");
    }
    for name in words::marks::MARK {
        let known = words::own::PLAY.contains(&name);
        assert!(known || marks.contains(&format!("`{name}`")), "{name}");
    }
}
