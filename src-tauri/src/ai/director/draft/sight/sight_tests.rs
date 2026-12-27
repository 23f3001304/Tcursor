use crate::ai::context::take::tests::{ev, take};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::eyes::{Eyes, Frame};
use crate::ai::director::tools::{run, tool, Reply};
use crate::ai::screen::drawn::{tool as page, Page};
use crate::ai::screen::Area;
use crate::edit::model::EditDoc;
use crate::events::model::EventKind;
use crate::ports::words::Word;
use serde_json::{json, Value};

// A drawn tool. At 5 s its button is pressed and says something else, at 12 s another row is picked.
struct DrawnEyes;

fn at(ms: u32) -> Page {
    match ms {
        0..5_100 => page(0, "Plan a swim"),
        5_100..12_100 => page(0, "Swim at six"),
        _ => page(2, "Swim at six"),
    }
}

impl Eyes for DrawnEyes {
    fn recording(&mut self, ms: u32) -> Result<Frame, String> {
        Ok(at(ms).f)
    }
    fn draft(&mut self, _: &EditDoc, _: u32) -> Result<Frame, String> {
        Ok(at(0).f)
    }
    fn read(&self, f: &Frame) -> Vec<Vec<Word>> {
        let all = [at(0), at(8_000), at(20_000)];
        let same = all.into_iter().find(|p| p.f == *f);
        same.map(|p| p.said).unwrap_or_default()
    }
    fn window(&mut self, _: &EditDoc, _: u32) -> Option<Area> {
        Some(Area::of([0.07, 0.07, 0.86, 0.86]))
    }
}

pub(crate) fn workspace() -> Workspace {
    let t = take(
        30_000,
        vec![
            ev(0, EventKind::Move, 100, 100),
            ev(5_000, EventKind::Down, 1_640, 980),
            ev(12_000, EventKind::Down, 200, 336),
        ],
    );
    Workspace::with(t, false, Box::new(DrawnEyes))
}

fn ask(w: &mut Workspace, name: &str, given: Value) -> Reply {
    run(tool(name).unwrap(), w, &given)
}

#[test]
fn a_click_is_told_with_what_it_hit_and_what_it_changed() {
    let mut w = workspace();
    let r = ask(&mut w, "look_at_recording", json!({})).text;
    let line = |s: &str| {
        r.lines()
            .find(|l| l.starts_with(s))
            .unwrap_or_else(|| panic!("{r}"))
    };
    let first = line("5: ");
    assert!(first.contains("the surface \"Plan a swim\" [0.74"), "{r}");
    assert!(first.contains("Nothing else changes"), "{r}");
    let second = line("12: ");
    assert!(second.contains("the surface \"Lighthouse\""), "{r}");
    assert!(second.contains("this changes"), "{r}");
    assert!(second.contains("\"Lighthouse High water today\""), "{r}");
    assert!(line("A quiet camera").contains("[0.74"), "{r}");
}

#[test]
fn the_things_on_the_screen_are_listed_with_their_boxes_and_room_for_words() {
    let mut w = workspace();
    let r = ask(&mut w, "look_at_screen", json!({"at": 8})).text;
    assert!(
        r.contains("the surface \"Swim at six\" [0.74, 0.87, 0.23, 0.09]"),
        "{r}"
    );
    assert!(r.contains("Plain, nothing there: [0, "), "{r}");
    assert_eq!(w.pictures, 0, "it costs no picture");
}

#[test]
fn a_zoom_on_a_thing_shows_it_whole_and_says_so() {
    let mut w = workspace();
    let r = ask(
        &mut w,
        "apply",
        json!({"why": "The button", "ops": [
            {"do": "zoom", "from": 4, "to": 8, "on": [0.74, 0.87, 0.23, 0.09]},
            {"do": "zoom", "from": 9, "to": 11, "on": [0.02, 0.02, 0.95, 0.95]},
            {"do": "zoom", "from": 9, "to": 11, "on": [0.02, 0.02, 0.2, 0.2], "scale": 2},
        ]}),
    );
    assert!(r.text.contains("1 zoom: zoom z0"), "{}", r.text);
    assert!(!r.text.contains("runs through"), "{}", r.text);
    assert!(
        r.text.contains("2 zoom: REFUSED. this part fills nearly"),
        "{}",
        r.text
    );
    assert!(
        r.text.contains("3 zoom: REFUSED. \"on\" works out"),
        "{}",
        r.text
    );
    let z = &w.draft.zooms[0];
    assert!(z.scale > 1.5 && z.easing.starts_with("cubic"), "{z:?}");
    let shot = &w.shots()[0].1;
    let button = Area::of([0.74, 0.87, 0.23, 0.09]);
    assert!(button.inside(&shot.sees) > 0.99);
}

#[test]
fn a_zoom_that_is_given_another_part_goes_there() {
    let mut w = workspace();
    let ops = json!([{"do": "zoom", "from": 4, "to": 8, "on": [0.74, 0.87, 0.23, 0.09]}]);
    ask(&mut w, "apply", json!({"why": "a", "ops": ops}));
    let was = w.draft.zooms[0].clone();
    let ops =
        json!([{"do": "change", "id": "z0", "on": [0.01, 0.11, 0.19, 0.08], "feel": "quick"}]);
    let r = ask(&mut w, "apply", json!({"why": "b", "ops": ops}));
    let now = &w.draft.zooms[0];
    assert!(now.target != was.target && now.zoom_in_ms == 500, "{now:?}");
    assert!(r.text.contains("shows ["), "{}", r.text);
}
