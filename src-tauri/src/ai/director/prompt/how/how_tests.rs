use super::*;
use crate::ai::director::library::entry;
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
    for about in ["effects", "styles"] {
        let all = examples(about);
        assert!(all.len() > 3, "{about}");
        for v in all {
            let m = made::patched(&Made::default(), &v).unwrap_or_else(|e| panic!("{v}: {e}"));
            assert!(!m.parts.is_empty() && !m.name.is_empty());
        }
    }
}

#[test]
fn every_change_over_of_rectangles_and_letters_has_its_line() {
    let ready = made::recipes::ready();
    let text = part("cuts").unwrap();
    let own = ["grids", "blocks", "letters"];
    for r in ready.all.iter().filter(|r| own.contains(&r.group.as_str())) {
        assert!(text.contains(&format!("\n- {}: ", r.key)), "{}", r.key);
    }
    let all = examples("cuts");
    assert!(all.len() > 1);
    for v in all {
        let key = v["like"].as_str().unwrap();
        let r = made::recipes::named(key).unwrap_or_else(|| panic!("{key}"));
        let change = v.get("made").cloned().unwrap_or(serde_json::json!({}));
        made::patched(&r.made, &change).unwrap_or_else(|e| panic!("{v}: {e}"));
        for k in v["set"].as_object().into_iter().flatten() {
            assert!(
                r.made.knobs.iter().any(|own| own.key == *k.0),
                "{key}: {}",
                k.0
            );
        }
    }
}

#[test]
fn every_drawing_in_the_guide_can_be_drawn() {
    for about in [
        "graphics",
        "infographics",
        "charts",
        "drawing",
        "letters",
        "mixing",
        "space",
        "world",
        "scenes",
        "films",
        "craft",
        "explainers",
        "essays",
    ] {
        let all = examples(about);
        assert!(!all.is_empty(), "{about}");
        for v in all {
            let a =
                art::patched(&Art::default(), &v).unwrap_or_else(|e| panic!("{about}: {v}: {e}"));
            assert!(!a.parts.is_empty() && !a.say.is_empty(), "{about}: {v}");
        }
    }
    for g in art::ready::graphics::offered() {
        let told = match g.group.as_str() {
            "editorial" => part("infographics").unwrap().contains(&g.key),
            "forms" => entry(&g.key).is_some(),
            _ => part("graphics").unwrap().contains(&g.key),
        };
        assert!(told, "{}", g.key);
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
fn every_sound_in_the_guide_can_be_made_and_every_one_is_named() {
    use crate::ai::director::{fixture::workspace, ops::build::tests::put};
    let all = examples("sound");
    assert!(all.len() > 4);
    for v in all {
        put(&mut workspace().0, v.clone()).unwrap_or_else(|e| panic!("{v}: {e}"));
    }
    let text = part("sound").unwrap();
    let list = crate::sound::catalog::catalog();
    let effects = list.effects.iter().map(|e| &e.key);
    for key in effects.chain(list.styles.iter().map(|s| &s.key)) {
        assert!(text.contains(&format!("`{key}`")), "{key}");
    }
}

#[test]
fn every_narration_in_the_guide_can_be_said_and_its_picture_waits_for_the_words() {
    use crate::ai::director::{fixture::workspace, tools};
    use crate::make::fake::Place;
    let (mut w, _) = workspace();
    let place = Place::new("how-voice");
    w.making.bench = Some(place.0.clone());
    let all = examples("voice");
    let (said, drawn): (Vec<_>, Vec<_>) = all.iter().partition(|v| v.get("why").is_some());
    assert_eq!((said.len(), drawn.len()), (3, 2));
    for v in said {
        let r = tools::run(tools::tool("speak").unwrap(), &mut w, v);
        assert!(!r.error, "{v}: {}", r.text);
    }
    // The picture belongs to the first example, as it was said.
    let (mut w, _) = workspace();
    w.making.bench = Some(place.0.clone());
    tools::run(tools::tool("speak").unwrap(), &mut w, &all[0]);
    let scene = w.draft.clips.last().unwrap().clone();
    let secs = |ms: u32| ms as f64 / 1000.0;
    let (from, to) = (secs(scene.src_in_ms), secs(scene.src_out_ms));
    let op = serde_json::json!({"do": "graphic", "from": from, "to": to, "art": drawn[0]});
    let given = serde_json::json!({"why": "Drawing", "ops": [op]});
    let r = tools::run(tools::tool("apply").unwrap(), &mut w, &given);
    assert!(!r.error, "{}", r.text);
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
    assert!(part("styles").unwrap().contains("`flash`"));
    let own = &made::names::WORD;
    for name in made::names::EVERY
        .iter()
        .chain(&made::names::POINT)
        .chain(own)
    {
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

// Whoever reads which look fits a moment has to be able to take it.
#[test]
fn the_styles_name_only_looks_that_exist() {
    let text = part("styles").unwrap();
    let known = made::recipes::ready();
    let groups = [
        "dither", "signs", "print", "signal", "drawn", "surface", "colour", "time", "shine",
        "through", "flash",
    ];
    for g in groups {
        assert!(known.groups.iter().any(|k| k.key == g), "{g}");
        assert!(text.contains(&format!("- {g}: ")), "{g}");
        assert!(
            known
                .all
                .iter()
                .any(|r| r.group == g && text.contains(&r.key)),
            "{g}"
        );
    }
    let said = text.split(|c: char| !(c.is_ascii_lowercase() || c == '-'));
    let said = said.filter(|w| w.contains('-') && !w.starts_with('-') && !w.ends_with('-'));
    for word in said {
        assert!(made::recipes::named(word).is_some(), "{word}");
    }
}
