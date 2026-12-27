use super::*;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::plan::given::{Given, ALL_MS};
use crate::export::looks::plan::live::live_at;
use crate::export::scene::Scene;
use crate::export::types::RectF;

const MID: P2 = [667.0, 375.0];

fn with<T>(keys: &[&str], check: impl Fn(&[Told]) -> T) -> T {
    let s = Scene {
        screen: panel(192.0, 108.0, 1536.0, 864.0, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    };
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    let looks: Vec<_> = keys.iter().map(|k| Given::look(k, 1000, 6000)).collect();
    let m = given.at(3000);
    let live = live_at(&looks, 3000, ALL_MS).into_iter();
    let told: Vec<Told> = live.map(|l| Told::of(l, &m, m.units())).collect();
    check(&told)
}

#[test]
fn nothing_on_leaves_the_window_where_it_is() {
    let s = share(&[], MID);
    assert_eq!((s.pose, s.posed, s.hand), (FLAT, false, 1.0));
}

#[test]
fn one_look_alone_says_what_it_always_said() {
    with(&["tilt"], |told| {
        let (t, s) = (&told[0], share(&[(&told[0], 1.0)], MID));
        assert_eq!(s.pose, t.state.pose.unwrap());
        assert_eq!((s.sheen, s.slab), (t.state.sheen, t.state.slab));
        assert!((s.sheen_at - t.state.sheen_at).abs() < 1e-5);
    });
}

#[test]
fn a_look_that_counts_for_nothing_changes_nothing() {
    with(&["tilt", "push"], |told| {
        let one = share(&[(&told[0], 1.0)], MID);
        let two = share(&[(&told[0], 1.0), (&told[1], 0.0)], MID);
        assert!((one.pose.ry - two.pose.ry).abs() < 1e-4);
        assert!((one.pose.grow - two.pose.grow).abs() < 1e-4);
        assert!((one.sheen_at - two.sheen_at).abs() < 1e-5);
        assert_eq!((one.slab, one.back, one.far), (two.slab, two.back, two.far));
    });
}

#[test]
fn a_change_over_says_nothing_about_the_window() {
    with(&["burn"], |told| {
        assert_eq!(share(&[(&told[0], 1.0)], MID), share(&[], MID));
    });
}
