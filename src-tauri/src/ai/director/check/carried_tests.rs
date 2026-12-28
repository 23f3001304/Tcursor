use crate::ai::director::check::check;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool};
use serde_json::{json, Value};

fn found(ops: Value) -> Vec<String> {
    let (mut w, _) = workspace();
    let r = run(
        tool("apply").unwrap(),
        &mut w,
        &json!({"why": "Test", "ops": ops}),
    );
    assert!(!r.text.contains("REFUSED"), "{}", r.text);
    check(&mut w)
}

fn page(from: f32, to: f32, id: &str, come: Value) -> Value {
    json!({"do": "graphic", "from": from, "to": to, "art": {"say": id, "behind": {"tone": "ground", "much": 1},
        "parts": [{"id": id, "kind": "oval", "x": 700, "y": 350, "w": 200, "h": 200, "fill": "accent", "come": come}]}})
}

fn line(ops: Value, about: &str) -> Option<String> {
    found(ops).into_iter().find(|l| l.contains(about))
}

#[test]
fn a_part_that_goes_on_from_nothing_is_named() {
    let on = |part: &str| json!({"how": "carry", "part": part});
    let first = || page(1.0, 4.0, "sun", json!({"how": "pop"}));
    let good = json!([first(), page(4.0, 7.0, "moon", on("sun"))]);
    assert_eq!(line(good, "goes on with"), None);
    let apart = line(
        json!([first(), page(4.5, 7.0, "moon", on("sun"))]),
        "goes on with",
    );
    assert!(apart.unwrap().contains("4.5 s"));
    let other = json!([first(), page(4.0, 7.0, "moon", on("star"))]);
    assert!(line(other, "goes on with \"star\"").is_some());
}

#[test]
fn graphics_that_follow_each_other_like_slides_are_named_once() {
    let three = |come: Value| {
        let pop = || json!({"how": "pop"});
        json!([
            page(1.0, 4.0, "a", pop()),
            page(4.0, 7.0, "b", come),
            page(7.0, 9.0, "c", pop())
        ])
    };
    let bare = line(three(json!({"how": "pop"})), "like slides").expect("two bare joints");
    assert!(bare.contains("4, 7 s"), "{bare}");
    let carried = three(json!({"how": "carry", "part": "a"}));
    assert_eq!(line(carried, "like slides"), None);
}
