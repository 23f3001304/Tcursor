use super::*;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::fixture::workspace;
use crate::edit::look::LookValue;
use crate::edit::model::ZoomTarget;
use serde_json::json;

pub fn put(w: &mut Workspace, v: Value) -> Result<(), String> {
    let facts = Facts {
        shot: None,
        doc: &w.draft,
        dur_ms: w.take.dur_ms,
        has_webcam: w.has_webcam,
    };
    let ops = build(&v, &facts)?;
    w.edit(ops).map(drop).ok_or("nothing changed".to_string())
}

pub fn no(w: &mut Workspace, v: Value, says: &str) {
    let was = w.draft.clone();
    let why = put(w, v).unwrap_err();
    assert!(why.contains(says), "\"{why}\" does not say \"{says}\"");
    assert_eq!(w.draft, was);
}

#[test]
fn a_zoom_lands_where_it_was_asked_for_and_moves_as_slowly() {
    let (mut w, _) = workspace();
    let v = json!({"do": "zoom", "from": 4, "to": 9, "scale": 2, "at": [0.8, 0.2], "move_in": 0.8});
    put(&mut w, v).unwrap();
    let z = &w.draft.zooms[0];
    assert_eq!((z.start_ms, z.end_ms, z.zoom_in_ms), (4_000, 9_000, 800));
    assert_eq!(z.target, ZoomTarget::Fixed { x: 0.8, y: 0.2 });
    let calmer = json!({"do": "change", "id": "z0", "scale": 1.5, "to": 8});
    put(&mut w, calmer).unwrap();
    let z = &w.draft.zooms[0];
    assert_eq!((z.start_ms, z.end_ms, z.scale), (4_000, 8_000, 1.5));
    assert_eq!(z.target, ZoomTarget::Fixed { x: 0.8, y: 0.2 }, "untouched");
    let short = json!({"do": "zoom", "from": 1, "to": 1.5, "scale": 2, "follow": true});
    no(&mut w, short, "too short to move in and out");
}

#[test]
fn looks_are_checked_against_the_catalogue() {
    let (mut w, _) = workspace();
    let look = |more: Value| {
        let mut v = json!({"do": "look", "look": "tilt", "from": 2, "to": 8});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    no(
        &mut w,
        look(json!({"look": "tilted"})),
        "Did you mean tilt?",
    );
    no(
        &mut w,
        look(json!({"set": {"bend": 1}})),
        "It has side, from, shine",
    );
    no(
        &mut w,
        look(json!({"set": {"shine": 4}})),
        "a number from 0 to 1",
    );
    no(&mut w, look(json!({"set": {"side": "up"}})), "one of ");
    no(&mut w, look(json!({"whole": true})), "for one moment");
    no(&mut w, look(json!({"look": "lift"})), "needs \"box\"");
    no(&mut w, look(json!({"look": "layers"})), "needs \"parts\"");
    no(&mut w, look(json!({"look": "box"})), "needs \"moments\"");
    no(
        &mut w,
        json!({"do": "look", "look": "tilt"}),
        "\"from\" and \"to\"",
    );
    put(
        &mut w,
        look(json!({"strength": 0.4, "set": {"shine": 0.1}})),
    )
    .unwrap();
    let k = &w.draft.looks[0];
    assert_eq!((k.start_ms, k.end_ms, k.strength), (2_000, 8_000, 0.4));
    assert_eq!(k.set["shine"], LookValue::Amount(0.1));
    put(&mut w, json!({"do": "look", "look": "film", "whole": true})).unwrap();
    assert!(w.draft.looks[1].whole);
    let lift = json!({"do": "change", "id": "look0", "look": "lift"});
    no(&mut w, lift, "needs \"box\"");
}

#[test]
fn the_words_of_a_ready_made_look_can_be_moved_and_faded() {
    let (mut w, _) = workspace();
    let title =
        |stand: Value| json!({"do": "look", "look": "title", "from": 2, "to": 6, "stand": stand});
    no(&mut w, title(json!({"opacity": 0.5})), "alpha");
    let tilt = json!({"do": "look", "look": "tilt", "from": 2, "to": 8, "stand": {"alpha": 0.5}});
    no(&mut w, tilt, "no words");
    put(&mut w, title(json!({"alpha": 0.5, "at": [0.1, 0.2]}))).unwrap();
    put(
        &mut w,
        json!({"do": "change", "id": "look0", "stand": {"dark": 0.2, "alpha": null}}),
    )
    .unwrap();
    let s = w.draft.looks[0].stand;
    assert_eq!((s.at, s.alpha, s.dark), ([0.1, 0.2], 1.0, Some(0.2)));
}

#[test]
fn marks_take_only_what_they_can_use() {
    let (mut w, _) = workspace();
    let mark = |kind: &str, more: Value| {
        let mut v = json!({"do": "mark", "kind": kind, "from": 2, "to": 8});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    no(&mut w, mark("blur", json!({})), "blur needs \"box\"");
    let area = json!({"box": [0.1, 0.1, 0.2, 0.2]});
    no(
        &mut w,
        mark("spotlight", area.clone()),
        "follows the pointer",
    );
    let dim = json!({"box": [0.1, 0.1, 0.2, 0.2], "dim": 0.5});
    no(&mut w, mark("blur", dim.clone()), "Use \"strength\"");
    put(&mut w, mark("highlight", dim)).unwrap();
    assert_eq!(w.draft.effects[0].dim, Some(0.5));
    let mut strong = area;
    strong["strength"] = 1.into();
    put(&mut w, mark("pixelate", strong)).unwrap();
    assert_eq!(w.draft.effects[1].strength, Some(0.12));
}

#[test]
fn what_does_not_exist_is_refused_by_name() {
    let (mut w, _) = workspace();
    let gone = json!({"do": "change", "id": "z7", "scale": 2});
    no(&mut w, gone, "There is no block \"z7\". The blocks are");
    no(
        &mut w,
        json!({"do": "remove", "ids": ["cap0", "x"]}),
        "\"x\"",
    );
    no(&mut w, json!({"do": "clear", "what": "looks"}), "no looks");
    let cam = json!({"do": "camera", "at": 2, "spot": [0.5, 0.5], "size": 0.3});
    no(&mut w, cam.clone(), "no webcam");
    no(
        &mut w,
        json!({"do": "change", "id": "cap0"}),
        "at least one field",
    );
    no(
        &mut w,
        json!({"do": "change", "id": "cap0", "to": 1}),
        "no time at all",
    );
    no(
        &mut w,
        json!({"do": "dissolve", "id": "cap0", "secs": 1}),
        "not a clip",
    );
    w.has_webcam = true;
    put(&mut w, cam).unwrap();
}

#[test]
fn clips_split_move_and_dissolve() {
    let (mut w, _) = workspace();
    put(&mut w, json!({"do": "split", "at": 10})).unwrap();
    no(
        &mut w,
        json!({"do": "dissolve", "id": "cl0", "secs": 1}),
        "first clip",
    );
    put(&mut w, json!({"do": "dissolve", "id": "cl1", "secs": 0.5})).unwrap();
    assert_eq!(w.draft.clips[1].transition_in_ms, 500);
    put(&mut w, json!({"do": "move_clip", "id": "cl1", "place": 0})).unwrap();
    assert_eq!(w.draft.clips[0].id, "cl1");
}

#[test]
fn a_split_can_be_undone_but_only_where_the_video_goes_on() {
    let (mut w, _) = workspace();
    let split = |at: u32| json!({"do": "split", "at": at});
    let join = |id: &str| json!({"do": "join", "id": id});
    put(&mut w, split(10)).unwrap();
    put(&mut w, split(15)).unwrap();
    let long = w.clock().finished_ms();
    no(&mut w, join("cl2"), "last clip");
    put(&mut w, join("cl1")).unwrap();
    assert_eq!((w.draft.clips.len(), w.clock().finished_ms()), (2, long));
    put(&mut w, json!({"do": "move_clip", "id": "cl1", "place": 0})).unwrap();
    no(&mut w, join("cl1"), "never one");
}

#[test]
fn every_kind_of_block_can_be_made_changed_and_removed() {
    let (mut w, _) = workspace();
    w.has_webcam = true;
    for (make, id, change) in [
        (
            json!({"do": "zoom", "from": 1, "to": 4, "scale": 2, "follow": true}),
            "z0",
            json!({"to": 5}),
        ),
        (
            json!({"do": "cut", "from": 14, "to": 15}),
            "c0",
            json!({"to": 16}),
        ),
        (
            json!({"do": "speed", "from": 17, "to": 19, "times": 2}),
            "s0",
            json!({"times": 3}),
        ),
        (
            json!({"do": "layout", "from": 1, "to": 4, "layout": "camera"}),
            "l0",
            json!({"layout": "presenter"}),
        ),
        (
            json!({"do": "text", "from": 1, "to": 4, "text": "Hi"}),
            "look0",
            json!({"words": {"face": {"size": 0.4}}}),
        ),
        (
            json!({"do": "caption", "from": 1, "to": 4, "text": "Hi"}),
            "cap1",
            json!({"text": "Ho"}),
        ),
        (
            json!({"do": "look", "look": "tilt", "from": 1, "to": 4}),
            "look0",
            json!({"strength": 0.2}),
        ),
        (
            json!({"do": "mark", "kind": "spotlight", "from": 1, "to": 4}),
            "e0",
            json!({"dim": 0.3}),
        ),
        (
            json!({"do": "camera", "at": 2, "spot": [0.5, 0.5], "size": 0.3}),
            "k0",
            json!({"at": 3}),
        ),
    ] {
        put(&mut w, make.clone()).unwrap_or_else(|e| panic!("{make}: {e}"));
        let mut c = change.clone();
        (c["do"], c["id"]) = ("change".into(), id.into());
        put(&mut w, c).unwrap_or_else(|e| panic!("{id} {change}: {e}"));
        put(&mut w, json!({"do": "remove", "ids": [id]})).unwrap_or_else(|e| panic!("{id}: {e}"));
    }
}
