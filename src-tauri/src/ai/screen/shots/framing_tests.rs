use super::*;
use crate::ai::screen::drawn::tool;
use crate::ai::screen::ALL;

const INSET: Area = Area {
    x: 0.07,
    y: 0.07,
    w: 0.86,
    h: 0.86,
};

fn holds(s: &Shot, a: &Area) -> bool {
    a.inside(&s.sees) > 0.999
}

#[test]
fn it_shows_the_whole_thing_and_cuts_nothing_that_it_could_leave_out() {
    let screen = tool(1, "Plan a swim").screen();
    for window in [ALL, INSET] {
        for t in &screen.things {
            let Some(s) = frame(&t.at, &window, &screen.things, CLOSEST) else {
                assert!(t.at.w > 0.6 || t.at.h > 0.6, "{t:?}");
                continue;
            };
            assert!(holds(&s, &t.at), "{t:?} {s:?}");
            let small = s
                .cuts
                .iter()
                .filter(|c| c.at.size() < 0.05 && c.sort != Sort::Picture);
            let small: Vec<_> = small.collect();
            assert!(small.is_empty(), "{:?} cuts {small:?}", t.name);
        }
    }
}

#[test]
fn a_button_in_a_corner_is_shown_close_with_what_belongs_to_it() {
    let screen = tool(1, "Plan a swim").screen();
    let button = screen.at(0.86, 0.91).unwrap().at;
    let s = frame(&button, &INSET, &screen.things, CLOSEST).unwrap();
    assert!((1.5..=CLOSEST * CLOSER).contains(&s.scale), "{s:?}");
}

#[test]
fn a_thing_as_large_as_the_screen_needs_no_zoom() {
    let most = Area::of([0.05, 0.05, 0.9, 0.9]);
    assert_eq!(frame(&most, &ALL, &[], CLOSEST), None);
}

#[test]
fn the_place_it_gives_is_the_place_the_camera_shows() {
    let screen = tool(1, "Plan a swim").screen();
    for t in &screen.things {
        if let Some(s) = frame(&t.at, &INSET, &screen.things, CLOSEST) {
            let again = shown(s.at, s.scale, &INSET, &screen.things);
            assert!(s.sees.same(&again.sees) > 0.99, "{s:?} {again:?}");
        }
    }
}

#[test]
fn what_an_edge_runs_through_is_named() {
    let screen = tool(1, "Plan a swim").screen();
    let s = shown([0.6, 0.62], 1.6, &ALL, &screen.things);
    let names: Vec<&str> = s.cuts.iter().map(|t| t.name.as_str()).collect();
    assert!(names.contains(&"Plan a swim"), "{names:?} {:?}", s.sees);
}

#[test]
fn a_zoom_into_a_corner_stays_on_the_window() {
    let screen = tool(1, "Plan a swim").screen();
    let button = screen.at(0.86, 0.91).unwrap().at;
    let s = frame(&button, &INSET, &screen.things, CLOSEST).unwrap();
    let ground = 1.0 - s.sees.meet(&ALL).size() / s.sees.size();
    assert!(ground < 0.2, "{ground} {s:?}");
}

#[test]
fn a_dialog_that_nearly_fits_is_shown_whole_and_in_the_middle() {
    let panel = |at: [f32; 4]| Thing {
        at: Area::of(at),
        sort: Sort::Panel,
        name: String::new(),
    };
    let dialog = Area::of([0.32, 0.14, 0.36, 0.59]);
    let things = [
        panel([0.32, 0.14, 0.36, 0.59]),
        panel([0.71, 0.14, 0.26, 0.12]),
        panel([0.17, 0.14, 0.26, 0.12]),
    ];
    let fields = Area::of([0.34, 0.25, 0.32, 0.44]);
    let s = frame(&fields, &INSET, &things, CLOSEST).unwrap();
    assert!(holds(&s, &dialog), "{s:?}");
    assert!(
        (s.sees.middle()[0] - dialog.middle()[0]).abs() < 0.02,
        "{s:?}"
    );
    assert!(s.scale > 1.6, "{s:?}");
}

#[test]
fn a_bar_of_a_wide_chart_is_shown_close_and_not_the_whole_chart() {
    let panel = |at: [f32; 4]| Thing {
        at: Area::of(at),
        sort: Sort::Panel,
        name: String::new(),
    };
    let things = [
        panel([0.17, 0.14, 0.8, 0.57]),
        panel([0.9, 0.29, 0.05, 0.34]),
    ];
    let bar = Area::of([0.89, 0.22, 0.07, 0.43]);
    let s = frame(&bar, &INSET, &things, CLOSEST).unwrap();
    assert!(s.scale > 1.7, "{s:?}");
}

// A headline right beside a full side bar: no strip of the bar at the edge of the picture.
#[test]
fn a_side_bar_is_in_the_picture_whole_or_not_at_all() {
    let thing = |sort: Sort, at: [f32; 4]| Thing {
        at: Area::of(at),
        sort,
        name: String::new(),
    };
    let bar = Area::of([0.0, 0.0, 0.21, 1.0]);
    let mut things = vec![
        thing(Sort::Panel, [0.0, 0.0, 0.21, 1.0]),
        thing(Sort::Panel, [0.21, 0.0, 0.79, 1.0]),
        thing(Sort::Panel, [0.47, 0.21, 0.5, 0.21]),
        thing(Sort::Picture, [0.23, 0.21, 0.74, 0.62]),
    ];
    for y in [0.15, 0.23, 0.31, 0.39] {
        things.push(thing(Sort::Words, [0.025, y, 0.065, 0.018]));
        things.push(thing(Sort::Words, [0.156, y, 0.03, 0.017]));
    }
    let head = Area::of([0.24, 0.06, 0.23, 0.12]);
    let s = frame(&head, &INSET, &things, CLOSEST).unwrap();
    assert!(holds(&s, &head) && s.scale > 2.0, "{s:?}");
    let words = things.iter().filter(|t| t.sort == Sort::Words);
    let halves = words.filter(|t| (0.001..0.999).contains(&t.at.inside(&s.sees)));
    let part = bar.meet(&s.sees).w / bar.w;
    assert!(!(0.01..0.9).contains(&part) && halves.count() == 0, "{s:?}");
}

#[test]
fn one_line_may_fill_the_picture_when_that_is_asked_for() {
    let line = Area::of([0.42, 0.45, 0.16, 0.06]);
    let s = |closest| frame(&line, &INSET, &[], closest).unwrap().scale;
    assert!(s(TIGHT) > s(CLOSEST) + 0.5, "{} {}", s(TIGHT), s(CLOSEST));
}

#[test]
fn a_strip_of_a_side_bar_is_named_when_a_place_is_chosen_by_hand() {
    let mut bar = tool(1, "Plan a swim").screen().things[0].clone();
    (bar.name, bar.at) = ("Side bar".into(), Area::of([0.0, 0.0, 0.2, 1.0]));
    let named = |x: f32| shown([x, 0.3], 3.4, &ALL, &[bar.clone()]).cuts.len();
    assert_eq!((named(0.33), named(0.4)), (1, 0));
}

#[test]
fn a_large_number_is_in_the_picture_whole_or_not_at_all() {
    let number = |at: [f32; 4]| Thing {
        sort: Sort::Words,
        name: "1,960".into(),
        at: Area::of(at),
    };
    let button = Area::of([0.88, 0.04, 0.09, 0.05]);
    for wide in 0..12 {
        let things = [number([0.45, 0.15, 0.07 + 0.005 * wide as f32, 0.035])];
        let s = frame(&button, &INSET, &things, CLOSEST).unwrap();
        let part = things[0].at.inside(&s.sees);
        assert!(
            !(0.0001..0.999).contains(&part),
            "{wide} {part} {:?}",
            s.sees
        );
    }
}

// What was read on a page of invoices, before and after its button opened a dialog.
fn invoices() -> Vec<Thing> {
    let of = |sort: Sort| {
        move |at: &[f32; 4]| Thing {
            sort,
            name: String::new(),
            at: Area::of(*at),
        }
    };
    let panels = [
        [0.0, 0.0, 0.138, 1.0],
        [0.138, 0.0, 0.863, 1.0],
        [0.882, 0.043, 0.087, 0.054],
        [0.169, 0.135, 0.256, 0.124],
        [0.441, 0.135, 0.256, 0.122],
        [0.711, 0.137, 0.257, 0.119],
        [0.169, 0.293, 0.8, 0.474],
        [0.318, 0.141, 0.365, 0.589],
        [0.342, 0.27, 0.317, 0.054],
        [0.342, 0.372, 0.317, 0.054],
    ];
    let words = [
        [0.168, 0.05, 0.099, 0.038],
        [0.182, 0.162, 0.095, 0.068],
        [0.454, 0.162, 0.081, 0.068],
        [0.727, 0.162, 0.094, 0.068],
        [0.342, 0.183, 0.097, 0.025],
        [0.182, 0.375, 0.067, 0.017],
        [0.615, 0.375, 0.032, 0.013],
        [0.758, 0.375, 0.038, 0.016],
    ];
    let panels = panels.iter().map(of(Sort::Panel));
    panels.chain(words.iter().map(of(Sort::Words))).collect()
}

const WINDOW: Area = Area {
    x: 0.072,
    y: 0.072,
    w: 0.856,
    h: 0.856,
};

fn scrap(s: &Shot, a: [f32; 4]) -> bool {
    (0.0001..0.999).contains(&Area::of(a).inside(&s.sees))
}

#[test]
fn it_goes_a_touch_closer_to_leave_a_digit_out() {
    let things = invoices();
    let button = Area::of([0.88, 0.04, 0.09, 0.05]);
    let s = frame(&button, &WINDOW, &things, CLOSEST).unwrap();
    assert!(!scrap(&s, [0.454, 0.162, 0.081, 0.068]), "{:?}", s.sees);
    assert!(s.scale <= CLOSEST * CLOSER);
}

#[test]
fn no_scrap_of_a_heading_stands_above_a_dialog() {
    let things = invoices();
    let dialog = Area::of([0.32, 0.14, 0.36, 0.59]);
    let s = frame(&dialog, &WINDOW, &things, CLOSEST).unwrap();
    assert!(!scrap(&s, [0.168, 0.05, 0.099, 0.038]), "{:?}", s.sees);
    assert!(holds(&s, &Area::of([0.318, 0.141, 0.365, 0.589])));
}
