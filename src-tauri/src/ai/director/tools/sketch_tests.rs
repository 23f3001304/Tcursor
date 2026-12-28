use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::{run, tool, Reply};
use crate::ai::frames::extract::jpeg_dims;
use serde_json::{json, Value};

fn ask(w: &mut crate::ai::director::draft::workspace::Workspace, given: Value) -> Reply {
    run(tool("storyboard").unwrap(), w, &given)
}

fn story() -> Value {
    json!({"who": "A lamp in a shop window", "wants": "to be seen", "but": "everybody walks past", "turn": "the street goes dark", "so": "one person stops"})
}

fn frame(id: &str, at: f32) -> Value {
    json!({"id": id, "at": at, "see": "A lamp", "light": "From the left", "things": [
        {"id": "lamp", "of": "photo", "say": "lamp", "at": [100, 100, 900, 700]}]})
}

#[test]
fn a_sketch_is_answered_with_a_picture_and_with_what_is_weak() {
    let (mut w, _) = workspace();
    let r = ask(&mut w, json!({"frames": [frame("a", 0.0)]}));
    assert!(
        r.error && r.text.contains("who, wants, but, turn, so"),
        "{}",
        r.text
    );
    let mut half = story();
    half.as_object_mut().unwrap().remove("turn");
    let r = ask(&mut w, json!({"story": half, "frames": [frame("a", 0.0)]}));
    assert!(r.error && r.text.contains("in it turn."), "{}", r.text);
    let r = ask(
        &mut w,
        json!({"story": story(), "frames": [frame("a", 0.0)]}),
    );
    assert!(r.error && r.text.contains("needs \"rule\""), "{}", r.text);
    let given =
        json!({"story": story(), "rule": "One lamp", "frames": [frame("a", 0.0), frame("b", 9.0)]});
    let seen = std::sync::Arc::new(std::sync::Mutex::new(0));
    let shown = seen.clone();
    w.drawn = Some(Box::new(move |pages| *shown.lock().unwrap() += pages.len()));
    let r = ask(&mut w, given);
    assert!(!r.error, "{}", r.text);
    assert_eq!(jpeg_dims(&r.pictures[0]).unwrap().0, 1920);
    assert!(
        r.text.contains("a to b: 9.0 s with no main frame"),
        "{}",
        r.text
    );
    assert!(w.plan().sketch[0].starts_with("data:image/jpeg;base64,"));
    assert_eq!(*seen.lock().unwrap(), 1);
    let wrong = ask(&mut w, json!({"frames": [{"id": "c", "at": 1}]}));
    assert!(
        wrong.error && wrong.text.contains("missing field"),
        "{}",
        wrong.text
    );
    assert_eq!(w.board.frames.len(), 2);
}

#[test]
fn the_sketch_lies_over_the_film_at_its_own_moments() {
    let (mut w, seen) = workspace();
    assert!(ask(&mut w, json!({"beside": true})).error);
    let given = json!({"story": story(), "rule": "One lamp", "frames": [frame("a", 0.5), frame("b", 4.0), frame("c", 99.0)]});
    ask(&mut w, given);
    let r = ask(&mut w, json!({"beside": true}));
    assert_eq!(*seen.lock().unwrap(), [(true, 500), (true, 4_000)]);
    assert!(
        r.text.contains("After the end of the film: c."),
        "{}",
        r.text
    );
    assert_eq!(r.pictures.len(), 1);
}
