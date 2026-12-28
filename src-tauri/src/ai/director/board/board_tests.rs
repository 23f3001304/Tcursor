use super::notes::notes;
use super::page::{alone, pages};
use super::*;
use serde_json::json;

fn frames(v: Value) -> Vec<Frame> {
    serde_json::from_value(v).unwrap()
}

fn board(v: Value) -> Board {
    let mut b = Board {
        story: Default::default(),
        rule: "One lamp that is never switched off".into(),
        sheet: [1600.0, 900.0],
        frames: Vec::new(),
    };
    b.put(frames(v), &[]).unwrap();
    b
}

fn two() -> Value {
    json!([
        {"id": "desk", "at": 0.5, "see": "A desk at night from close by", "light": "One lamp from the left, warm, wood", "camera": "Slow push to the lamp", "to": [80, 40, 900, 506],
         "things": [
            {"id": "lamp", "of": "photo", "say": "brass lamp, cut off at the top", "at": [80, -80, 520, 700], "deep": "front"},
            {"id": "wall", "of": "light", "say": "warm pool", "at": [200, 60, 900, 700], "deep": "back"},
            {"id": "line", "of": "letters", "say": "It is late.", "at": [820, 560, 640, 160]}],
         "next": "The bulb becomes the dot of the i", "becomes": {"lamp": "dot"}},
        {"id": "word", "at": 3, "because": "But the light goes out", "see": "One word as large as the picture", "light": "Its dot is the only light", "to": [0, 0, 1600, 900],
         "things": [
            {"id": "dot", "of": "light", "say": "the lamp's light", "at": [1050, 60, 220, 220], "deep": "front"},
            {"id": "night", "of": "letters", "say": "night", "at": [-60, 220, 1720, 640]}]}
    ])
}

fn dark(p: &crate::ai::director::eyes::Frame, x: u32, y: u32) -> bool {
    p.px[((y * p.w + x) * 4) as usize] < 160
}

#[test]
fn a_sketch_is_a_page_with_every_frame_on_it() {
    let b = board(two());
    let all = pages(&b);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].w, 1920);
    assert!(all[0].h < 700);
    let many: Vec<Value> = (0..20)
        .map(|i| {
            let mut f = two()[1].clone();
            f["id"] = format!("f{i}").into();
            f["at"] = i.into();
            f
        })
        .collect();
    let all = pages(&board(many.clone().into()));
    assert!(all.len() == 2 && all.iter().all(|p| p.h <= 1900));
    let mut tall = board(many.into());
    tall.sheet = [900.0, 1600.0];
    assert!(pages(&tall).iter().all(|p| p.w == 1920 && p.h <= 1900));
}

#[test]
fn what_reaches_beyond_the_sheet_ends_at_its_edge() {
    let b = board(two());
    let one = alone(&b, 1, 800);
    assert_eq!((one.w, one.h), (800, 450));
    // The word is drawn, and the ground beside it is paper.
    assert!((200..400).any(|y| (0..800).any(|x| dark(&one, x, y))));
    assert!(!dark(&one, 20, 40));
}

#[test]
fn a_frame_with_a_known_id_takes_the_place_of_the_old_one() {
    let mut b = board(two());
    let mut new = two()[1].clone();
    new["at"] = 0.1.into();
    b.put(frames(json!([new])), &[]).unwrap();
    let order: Vec<&str> = b.frames.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(order, ["word", "desk"]);
    b.put(Vec::new(), &["word".into()]).unwrap();
    assert_eq!(b.frames.len(), 1);
    let was = b.clone();
    assert!(b.put(Vec::new(), &["desk".into()]).is_err());
    let mut twice = two()[0].clone();
    twice["things"][1]["id"] = "lamp".into();
    let why = b.put(frames(json!([twice])), &[]).unwrap_err();
    assert!(why.contains("two things are called \"lamp\""), "{why}");
    assert_eq!(b, was);
}

#[test]
fn a_thing_goes_over_by_its_id_or_by_what_it_becomes() {
    let b = board(two());
    let over = b.over(0);
    assert_eq!(over.len(), 1);
    assert_eq!((&*over[0].0.id, &*over[0].1.id), ("lamp", "dot"));
    assert!(b.over(1).is_empty());
}

#[test]
fn a_good_sketch_has_no_weak_places() {
    assert_eq!(notes(&board(two())), Vec::<String>::new());
}

#[test]
fn a_row_of_slides_is_told_what_it_is() {
    let slide = |i: usize| {
        json!({"id": format!("s{i}"), "at": 2 + i * 7, "see": "A sentence", "light": "none",
            "things": [{"id": format!("w{i}"), "of": "letters", "say": "Work together with everyone you know, all of the time", "at": [500, 400, 600, 100]}]})
    };
    let said = notes(&board((0..4).map(slide).collect())).join("\n");
    for s in [
        "has to stand within 1.5 s",
        "s0 to s1: nothing goes over",
        "s0 and s1 are laid out alike",
        "s0 to s1: 7.0 s with no main frame",
        "a row of slides",
        "one plane only",
        "stands in the middle",
        "the camera stands still",
        "s0: 10 words are too many",
        "s0: nothing is large",
    ] {
        assert!(said.contains(s), "no \"{s}\" in\n{said}");
    }
}

#[test]
fn frames_that_only_come_one_after_the_other_are_called_a_list() {
    let said = |because: [&str; 3]| {
        let f = |(i, b): (usize, &&str)| {
            json!({"id": format!("f{i}"), "at": i, "because": b, "see": "A key", "light": "none", "things": [
                {"id": "key", "of": "photo", "say": "key", "at": [100 * i, 100, 1200, 700]}]})
        };
        notes(&board(because.iter().enumerate().map(f).collect())).join("\n")
    };
    let list = said(["", "and then it is morning", "So he looks again"]);
    assert!(list.contains("f1: say in \"because\""), "{list}");
    let calm = said(["", "so he looks", "\"So\", he goes"]);
    assert!(calm.contains("nothing gets in the way"), "{calm}");
    let good = said(["", "But nobody knows it", "so he looks again"]);
    assert!(
        !good.contains("because") && !good.contains("in the way"),
        "{good}"
    );
}

#[test]
fn a_story_with_an_empty_line_is_not_told_yet() {
    let mut s: story::Story =
        serde_json::from_value(json!({"who": "a key", "wants": "its door", "but": " "})).unwrap();
    assert_eq!(s.missing(), ["but", "turn", "so"]);
    (s.but, s.turn, s.so) = ("no name".into(), "a number".into(), "it opens".into());
    assert!(s.missing().is_empty());
}

#[test]
fn things_out_of_plain_shapes_are_called_clip_art() {
    let f = |i: usize| {
        json!({"id": format!("f{i}"), "at": i, "see": "A house", "light": "none", "things": [
            {"id": "house", "of": "shape", "say": "house", "at": [100 * i, 100, 1200, 700]},
            {"id": "sun", "of": "shape", "say": "sun", "at": [1200, 50, 200, 200], "round": true, "deep": "back"}]})
    };
    let said = notes(&board((0..3).map(f).collect())).join("\n");
    assert!(said.contains("look like clip art"), "{said}");
}

#[test]
fn the_sheet_has_the_shape_of_the_film() {
    assert_eq!(sheet_of("vertical_9x16", (0, 0)), [900.0, 1600.0]);
    assert_eq!(sheet_of("source", (1920, 1200)), [1600.0, 1000.0]);
    assert_eq!(sheet_of("wide_16x9", (10, 10)), [1600.0, 900.0]);
}

#[test]
#[ignore = "draws the sketch in the file SKETCH into the folder OUT"]
fn draw_the_given_sketch() {
    let from = std::env::var("SKETCH").unwrap();
    let v: Value = serde_json::from_slice(&std::fs::read(from).unwrap()).unwrap();
    let mut b = board(v["frames"].clone());
    b.rule = v["rule"].as_str().unwrap_or_default().into();
    b.story = serde_json::from_value(v["story"].clone()).unwrap_or_default();
    println!("{}", notes(&b).join("\n"));
    for (i, p) in pages(&b).iter().enumerate() {
        let jpg = crate::ai::director::eyes::sheet::jpeg(p).unwrap();
        let to = std::path::Path::new(&std::env::var("OUT").unwrap()).join(format!("page{i}.jpg"));
        std::fs::write(to, jpg).unwrap();
    }
}
