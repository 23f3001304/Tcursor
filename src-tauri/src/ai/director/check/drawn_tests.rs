use super::*;
use crate::ai::director::check::check;
use crate::ai::director::fixture::workspace;
use crate::ai::director::library::library;
use crate::ai::director::tools::{run, tool};
use crate::edit::art::ready::graphics::{graphics, Graphic};
use crate::edit::art::{patched, GRAPHIC};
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

#[test]
fn a_graphic_that_is_gone_before_it_is_read_is_named_with_the_time_it_needs() {
    let op = |to: u32| json!([{"do": "graphic", "from": 1, "to": to, "like": "bars"}]);
    let short = found(op(3));
    assert!(short.iter().any(|l| l.contains("is on for 2")), "{short:?}");
    let long = found(op(10));
    assert!(!long.iter().any(|l| l.contains("is on for")), "{long:?}");
}

#[test]
fn a_picture_that_stands_still_like_a_slide_is_named() {
    let still = |ops: Value| found(ops).into_iter().find(|l| l.contains("stands still"));
    let steps = |to: u32, each: f32| json!([{"do": "graphic", "from": 1, "to": to, "like": "steps", "art": {"parts": {"step": {"come": {"how": "up", "secs": 0.5, "at": 0.4, "each": each}}}}}]);
    let slide = still(steps(9, 0.3)).expect("seven seconds of nothing");
    assert!(
        slide.contains("steps") || slide.contains("Steps"),
        "{slide}"
    );
    assert_eq!(still(steps(9, 2.2)), None, "they come while they are read");
    let part = |turn: Value| json!([{"do": "graphic", "from": 1, "to": 9, "art": {"say": "Sun", "behind": {"tone": "ground", "much": 1}, "parts": [{"id": "sun", "kind": "box", "w": 300, "h": 300, "turn": turn}]}}]);
    assert!(still(part(json!(10))).is_some());
    assert_eq!(still(part(json!("4 * sin(t)"))), None, "it moves");
    assert_eq!(
        still(part(json!([[0, 0], [6, 90]]))),
        None,
        "it turned until then"
    );
    let beside = json!([{"do": "graphic", "from": 1, "to": 9, "art": {"say": "Chip", "parts": [{"id": "chip", "kind": "box", "w": 300, "h": 90}]}}]);
    assert_eq!(still(beside), None, "the recording goes on beside it");
}

#[test]
fn letters_nobody_can_read_are_named_by_their_part() {
    let art = json!({"say": "Tiny", "parts": [{"id": "foot", "kind": "words", "text": "Source", "size": 12}]});
    let all = found(json!([{"do": "graphic", "from": 1, "to": 6, "art": art}]));
    assert!(
        all.iter()
            .any(|l| l.contains("foot") && l.contains("too small")),
        "{all:?}"
    );
}

fn faults(name: &str, art: &Value, secs: f32) -> Vec<String> {
    let art = patched(&Art::default(), art).unwrap_or_else(|m| panic!("{name}: {m}"));
    let mut doc = EditDoc::default();
    let mut k = crate::export::looks::plan::given::Given::look(GRAPHIC, 0, (secs * 1000.0) as u32);
    k.art = Some(Box::new(art));
    doc.looks.push(k);
    let clock = Clock::of(&doc, 600_000);
    let all = [
        too_short(&doc, &clock),
        too_long(&doc, &clock),
        too_small(&doc),
    ]
    .concat();
    all.into_iter()
        .map(|l| format!("{name} for {secs} s: {l}"))
        .collect()
}

#[test]
fn every_ready_made_graphic_has_the_time_it_says_and_letters_that_can_be_read() {
    let of = |g: &Graphic| faults(&g.key, &json!({"like": g.key}), g.secs);
    let found: Vec<String> = graphics().iter().flat_map(of).collect();
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_drawing_of_the_library_has_the_time_it_says_and_letters_that_can_be_read() {
    let whole = library().iter().filter(|e| e.is_whole());
    let found: Vec<String> = whole
        .flat_map(|e| faults(&e.key, e.art(), e.secs))
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn words_said_twice_are_read_once_and_a_pen_counts_as_something_that_comes() {
    let words = |id: &str| json!({"id": id, "kind": "words", "text": "Plan a weekend by the sea"});
    let mut art = json!({"parts": [words("typed"), words("sent")]});
    let of = |v: &Value| patched(&Art::default(), v).unwrap();
    assert_eq!(load(&of(&art)), (6, 0));
    assert_eq!(there(&of(&art)), 0.0);
    art["parts"][0]["star"] = json!({"mark": "#ffd84d", "at": 1.5, "secs": 0.5});
    assert_eq!(there(&of(&art)), 2.0);
    art["view"] = json!([{"on": [0, 0, 800, 450]}, {"at": 3, "secs": 1}]);
    assert_eq!(settled(&of(&art)), Some(4.0));
}

#[test]
fn what_stands_between_braces_is_no_word_to_read() {
    assert_eq!(plain("{0>128} videos {name}, all of them"), 5);
}

#[test]
fn a_film_of_graphics_without_a_sketch_is_told_so_until_there_is_one() {
    let op = |i: u32| json!({"do": "graphic", "from": i * 6, "to": i * 6 + 5, "like": "bars", "art": {"say": "A"}});
    let (mut w, _) = workspace();
    let mut ask = |name: &str, given: Value| run(tool(name).unwrap(), &mut w, &given).text;
    let two = ask("apply", json!({"why": "a", "ops": [op(0), op(1)]}));
    assert!(!two.contains("no storyboard"), "{two}");
    let three = ask("apply", json!({"why": "a", "ops": [op(2)]}));
    assert!(three.contains("no storyboard"), "{three}");
    assert!(ask("check", json!({})).contains("no storyboard"));
    let frame = json!({"id": "a", "at": 0, "see": "Bars", "light": "From above", "things": [
        {"id": "bars", "of": "data", "say": "bars", "at": [100, 100, 1200, 700]}]});
    let story = json!({"who": "a", "wants": "b", "but": "c", "turn": "d", "so": "e"});
    ask(
        "storyboard",
        json!({"story": story, "rule": "One line", "frames": [frame]}),
    );
    assert!(!ask("check", json!({})).contains("no storyboard"));
}

#[test]
fn a_graphic_in_a_graphic_is_read_with_it_and_its_letters_are_as_small_as_they_look() {
    let art = |h: f32| {
        json!({"say": "Mixed", "parts": [{"id": "left", "kind": "graphic", "w": h * 16.0 / 9.0, "h": h,
        "come": {"how": "up", "at": 1.5}, "art": {"parts": [
            {"id": "note", "kind": "words", "text": "Sold out by spring", "size": 40, "come": {"how": "up", "at": 1}}
        ]}}]})
    };
    let of = |h: f32| patched(&Default::default(), &art(h)).unwrap();
    assert!(
        (there(&of(900.0)) - 2.5).abs() < 0.6,
        "{}",
        there(&of(900.0))
    );
    assert!(load(&of(900.0)).0 > 0);
    let small = |h: f32| {
        let all = found(json!([{"do": "graphic", "from": 1, "to": 8, "art": art(h)}]));
        all.iter()
            .any(|l| l.contains("note") && l.contains("too small"))
    };
    assert!(!small(900.0) && small(250.0));
}

#[test]
fn a_sentence_about_the_rows_of_the_example_is_named_until_it_is_changed() {
    let art = |parts: Value| {
        json!([{"do": "graphic", "from": 1, "to": 8, "like": "bars",
            "art": {"data": {"rows": [["Editing", 14], ["Zooming", 6]]}, "parts": parts}}])
    };
    let left = |parts: Value| {
        let all = found(art(parts)).into_iter();
        all.filter(|l| l.contains("the example"))
            .collect::<Vec<_>>()
    };
    let old = left(json!({}));
    assert!(old.len() == 1 && old[0].contains("title") && old[0].contains("source"));
    let half = left(json!({"title": {"text": "Editing takes the most time"}}));
    assert!(half.len() == 1 && !half[0].contains("title"), "{half:?}");
    let own = json!({"title": {"text": "Editing takes the most time"}, "source": null});
    assert!(left(own).is_empty());
}

#[test]
fn small_print_and_the_names_a_chart_is_not_about_are_not_read() {
    let art = |focus: Value| {
        let rows = json!([["Asia, Everest", 8849], ["Europe, Elbrus", 5642]]);
        let chart = json!({"kind": "bars", "data": "rows", "focus": focus});
        let art = json!({"fit": "page", "data": {"rows": rows}, "parts": [
            {"kind": "words", "text": "Asia is higher", "size": 80},
            {"kind": "words", "text": "The highest mountains of two continents", "size": 22},
            {"kind": "chart", "chart": chart}]});
        load(&patched(&Art::default(), &art).unwrap())
    };
    assert_eq!(art(json!([])), (7, 2));
    assert_eq!(art(json!(["Asia, Everest"])), (5, 2));
}
