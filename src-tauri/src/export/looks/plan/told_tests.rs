use super::*;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::plan::given::{Given, ALL_MS};
use crate::export::looks::plan::live::live_at;
use crate::export::types::RectF;

const OUT: (u32, u32) = (1920, 1080);

fn scene() -> Scene {
    Scene {
        screen: panel(192.0, 108.0, 1536.0, 864.0, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    }
}

fn told<R>(key: &str, start: u32, end: u32, out_ms: u32, see: impl FnOnce(&Told) -> R) -> R {
    let scene = scene();
    let given = Given::new(&scene, OUT, (1280, 720));
    let m = given.at(out_ms);
    let looks = [Given::look(key, start, end)];
    let live = live_at(&looks, out_ms, ALL_MS)[0];
    see(&Told::of(live, &m, m.units()))
}

#[test]
fn a_look_sees_the_clicks_of_its_own_block_the_newest_first() {
    let ages = told("water", 1000, 6000, 2500, |t| {
        t.hits.iter().map(|h| h.age).collect::<Vec<_>>()
    });
    assert_eq!(ages.len(), 2);
    assert!((ages[0] - 0.5).abs() < 1e-3 && (ages[1] - 1.45).abs() < 1e-3);
    assert_eq!(told("water", 1500, 6000, 2500, |t| t.hits.len()), 1);
    assert_eq!(
        told("water", 1000, 9000, 8000, |t| t.hits.len()),
        0,
        "long gone"
    );
    assert_eq!(
        told("water", 1000, 9000, 8000, |t| t.now().clicks.len()),
        3,
        "but it was there"
    );
}

#[test]
fn a_box_lies_on_the_same_part_of_the_window_as_on_the_recording() {
    told("circle", 1000, 6000, 2000, |t| {
        let (n, win) = (t.now(), t.now().win);
        let [x0, y0, x1, y1] = n.rect.expect("the box of the look");
        let share = [x0 / win[0], y0 / win[1], x1 / win[0], y1 / win[1]];
        for (a, b) in share.iter().zip([0.3, 0.3, 0.6, 0.55]) {
            assert!((a - b).abs() < 1e-3, "{share:?}");
        }
    });
}

#[test]
fn words_without_times_of_their_own_share_the_time_of_their_line() {
    told("spoken-words", 1000, 9000, 2000, |t| {
        let words = t.now().words.to_vec();
        assert_eq!(words.len(), 6);
        assert_eq!(
            (words[0].text.as_str(), words[5].text.as_str()),
            ("Everything", "well")
        );
        assert!((words[0].from - 0.2).abs() < 1e-3 && (words[5].to - 5.0).abs() < 1e-3);
        assert!(words.windows(2).all(|w| (w[0].to - w[1].from).abs() < 1e-3));
    });
}

#[test]
fn the_blend_with_the_plain_picture_is_only_at_the_ends_of_a_block() {
    let show = |ms: u32| told("tilt", 1000, 6000, ms, |t| t.show());
    assert_eq!((show(1000), show(3000)), (0.0, 1.0));
    assert!(show(5990) < 0.5);
    let light = |ms: u32| told("sunlight", 1000, 6000, ms, |t| t.show());
    assert!(light(1250) > 0.3 && light(1250) < 0.7);
}

#[test]
fn a_look_that_points_at_a_click_stays_on_it() {
    let at = |ms: u32| told("target", 1500, 3500, ms, |t| t.now().follow);
    assert_eq!(at(1500), at(3400));
}
