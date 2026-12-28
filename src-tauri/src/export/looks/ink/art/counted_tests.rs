use super::draw::words;
use super::live::Live;
use super::part::due::{copies, due, Over};
use super::part::sheet;
use crate::edit::art::{patched, Art};
use crate::export::looks::ink::pen::{Ink, Page, Pen};
use serde_json::{json, Value};

const STRIP: f32 = 10.0;

fn made(art: Value) -> Art {
    patched(&Art::default(), &art).unwrap()
}

fn drawn(art: &Art, t: f32) -> Ink {
    let mut pen = Pen::new(Page::of(
        [1600.0, 900.0],
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ));
    let l = Live::of(art, t, 8.0);
    let ties = Default::default();
    sheet(&mut pen, &l, None, (None, &Default::default()), ties);
    pen.done()
}

#[test]
fn a_row_stands_there_as_often_as_it_counts() {
    let art = made(
        json!({"data": {"all": [["Cats", 30], ["Dogs", 12], ["None", 0]]}, "parts": [
        {"kind": "box", "w": 8, "h": 8, "x": "i * 10", "y": "row_at(i * 2) * 100", "fill": "ink",
         "many": {"data": "all", "units": 2, "lay": "still"}}]}),
    );
    let all = drawn(&art, 5.0).quads;
    let low = all.iter().filter(|q| q.0[2][1] > 90.0).count();
    assert_eq!((all.len(), low), (21, 6));
}

#[test]
fn what_follows_one_beat_moves_together() {
    let art = made(
        json!({"beats": {"sort": [[1, 0, "even"], [3, 1, "even"]], "far": "own * sort", "own": 400}, "parts": [
        {"kind": "box", "w": 10, "h": 10, "x": "far", "y": 0, "fill": "ink"},
        {"kind": "box", "w": 10, "h": 10, "x": "400 * sort", "y": "100 * sort", "fill": "ink"}]}),
    );
    let at = |t: f32| {
        drawn(&art, t)
            .quads
            .iter()
            .map(|q| q.0[2][0])
            .collect::<Vec<_>>()
    };
    let (before, half, after) = (at(0.9), at(2.0), at(4.0));
    assert!(half[0] > before[0] + 100.0 && after[0] > half[0] + 100.0);
    assert_eq!(half[0], half[1]);
}

#[test]
fn a_band_is_filled_between_its_edges_without_a_step_between_its_pieces() {
    let band = |t: Value| {
        made(json!({"parts": [{"kind": "line", "fill": "ink", "draw": t,
            "curve": ["u * 800", "200 + 50 * sin(u * 9)", "400 - 50 * cos(u * 7)"]}]}))
    };
    let all = drawn(&band(json!(1)), 5.0).quads;
    assert!(all.len() > 20 && all.iter().all(|q| q.0[1][2] == STRIP));
    // One piece ends where the next one begins.
    for two in all.windows(2) {
        assert_eq!(two[0].0[2][2..], two[1].0[2][..2]);
        assert_eq!(two[0].0[3][2..], two[1].0[3][..2]);
    }
    assert!(drawn(&band(json!(0.5)), 5.0).quads.len() < all.len());
}

#[test]
fn figures_can_all_be_as_wide_as_each_other() {
    let middles = |text: &str, even: bool| {
        let art = made(json!({"parts": [
            {"kind": "words", "text": text, "size": 80, "side": "left", "y": 400, "even": even}]}));
        let all = drawn(&art, 5.0).quads;
        all.iter()
            .map(|q| (q.0[2][0] + q.0[2][2]) / 2.0)
            .collect::<Vec<_>>()
    };
    let far = |even: bool| {
        let both = middles("1111", even).into_iter().zip(middles("8888", even));
        both.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
    };
    assert!(
        far(true) < 4.0 && far(false) > 24.0,
        "{} {}",
        far(true),
        far(false)
    );
}

#[test]
fn a_headline_hangs_from_its_upper_edge() {
    let room = |text: &str, level: &str| {
        let art = made(
            json!({"parts": [{"kind": "words", "text": text, "size": 60, "x": 0, "y": 200, "w": 400, "side": "left",
                "level": level}]}),
        );
        let [_, top, _, high] = words::room(&art.parts[0], &Live::of(&art, 5.0, 8.0), [0.0; 4]);
        [top, top + high / 2.0, top + high].map(f32::round)
    };
    let (short, long) = ("Here", "Here Here Here Here Here Here Here Here Here");
    for (level, nth) in [("top", 0), ("middle", 1), ("bottom", 2)] {
        assert_eq!(
            [room(short, level)[nth], room(long, level)[nth]],
            [200.0; 2]
        );
    }
    assert!(room(long, "top")[2] > room(short, "top")[2] + 100.0);
}

#[test]
fn a_sheet_can_take_the_shape_of_the_picture() {
    let art = made(json!({"size": [1600, 900], "fit": "page"}));
    assert_eq!(art.on([1920.0, 1080.0]).size, [1600.0, 900.0]);
    assert_eq!(art.on([1080.0, 1920.0]).size, [900.0, 1600.0]);
    let usual = made(json!({"size": [1600, 900]}));
    assert_eq!(usual.on([1080.0, 1920.0]).size, [1600.0, 900.0]);
}

#[test]
fn two_thousand_marks_take_a_moment() {
    let art = made(
        json!({"beats": {"sort": [[0, 0], [8, 1, "even"]]}, "data": {"all": [["a", 1400], ["b", 500], ["c", 100]]},
        "parts": [{"kind": "oval", "many": {"data": "all", "units": 1, "lay": "still"}, "w": 10, "h": 10, "fill": "ink",
            "x": "q = row_at(i); s = late(sort, i / n, 0.6); mix(800 + 9 * sqrt(i) * cos(i * 2.39996), 90 + mod(i - upto(q), 50) * 12, s)",
            "y": "q = row_at(i); s = late(sort, i / n, 0.6); mix(450 + 9 * sqrt(i) * sin(i * 2.39996), 90 + q * 200 + floor((i - upto(q)) / 50) * 12, s)"}]}),
    );
    drawn(&art, 3.0);
    let from = std::time::Instant::now();
    (0..10).for_each(|i| assert_eq!(drawn(&art, 3.0 + i as f32 / 60.0).quads.len(), 2000));
    let one = from.elapsed().as_secs_f32() * 100.0;
    println!("{one:.1} ms");
    assert!(one < 80.0, "{one} ms");
}

#[test]
fn a_year_has_no_comma_and_a_clock_has_two_figures() {
    let art = made(json!({"parts": [{"kind": "words", "text": "a"}]}));
    let l = Live::of(&art, 7.0, 10.0);
    let said = |text: &str| words::said(text, &l);
    assert_eq!(said("{1931 + t:0000}"), "1938");
    assert_eq!(said("{t:00}:{t * 6:00}"), "07:42");
    assert_eq!(said("{t * 1000:0}"), "7,000");
}

#[test]
fn what_rises_is_out_of_sight_before_and_shows_all_its_lines_after() {
    let art = made(
        json!({"parts": [{"kind": "words", "text": "One line and then another one below it", "x": 90, "y": 70,
            "w": 500, "size": 80, "side": "left", "level": "top", "come": {"how": "rise", "at": 2, "secs": 1}}]}),
    );
    assert!(drawn(&art, 1.9).quads.is_empty());
    let whole = drawn(&art, 4.0).quads.len();
    assert_eq!(drawn(&art, 2.95).quads.len(), whole);
}

#[test]
fn a_number_that_counts_says_the_same_on_both_pages_of_a_moving_frame() {
    let art = made(
        json!({"parts": [{"kind": "words", "text": "{500 * grow:2} {p:3} {0>900}",
        "come": {"how": "fade", "at": 0.2, "secs": 1}}]}),
    );
    let page = |aside: f32| {
        let l = Live {
            aside,
            ..Live::of(&art, 0.8 + aside, 4.0)
        };
        let part = &art.parts[0];
        words::said(&part.text, &due(part, &l, Over::default()).live)
    };
    assert_eq!(page(-0.008), page(0.008));
    assert_ne!(
        page(0.0),
        words::said(&art.parts[0].text, &Live::of(&art, 4.0, 4.0))
    );
}

#[test]
fn a_row_without_a_colour_wears_the_one_its_copies_name() {
    let tones = |many: Value| {
        let rows = json!([["India", 3], {"name": "Bangladesh", "value": 1, "tone": "#ff0000"}]);
        let art = made(
            json!({"tones": {"ink": "#0000ff", "accent": "#00ff00"}, "data": {"all": rows},
            "parts": [{"kind": "box", "w": 8, "h": 8, "fill": "row", "many": many}]}),
        );
        let mut out = Vec::new();
        copies(
            &art.parts[0],
            &Live::of(&art, 1.0, 8.0),
            Over::default(),
            |l, _, _| out.push(l.tone("row").unwrap().0),
        );
        out
    };
    let (red, green, blue) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    assert_eq!(tones(json!({"data": "all"})), [green, red]);
    assert_eq!(tones(json!({"data": "all", "tone": "ink"})), [blue, red]);
}
