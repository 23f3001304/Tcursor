use super::super::place::{sub, Place};
use super::super::shapes::{ball, cube, tube, walled};
use super::super::{picture, Eye, Scene, Skin, Thing};
use super::*;

fn plane(way: P3, at: f32) -> Plane {
    Plane { way, at }
}

fn area(m: &Mesh) -> f32 {
    let one = |f: &[u32; 3]| {
        let [a, b, c] = f.map(|i| m.points[i as usize]);
        long(cross(sub(b, a), sub(c, a))) / 2.0
    };
    m.faces.iter().map(one).sum()
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.01 * b.abs().max(0.1), "{a} is not {b}");
}

#[test]
fn a_plane_takes_a_side_away_and_leaves_a_flat_face() {
    let whole = cube([1.0, 0.6, 0.4], 0.0);
    let c = cut(&whole, &[plane([1.0, 0.0, 0.0], 0.2)]);
    let [lo, hi] = c.rest.room();
    near(lo[0], -0.5);
    near(hi[0], 0.2);
    let open = c.open.unwrap();
    near(area(&open), 0.24);
    assert!(open.normals.iter().all(|n| *n == [1.0, 0.0, 0.0]));
    assert!(open.points.iter().all(|p| (p[0] - 0.2).abs() < 1e-5));
    assert!(c.rest.sound() && open.sound());
}

#[test]
fn two_planes_take_only_their_corner() {
    let whole = cube([1.0, 1.0, 1.0], 0.0);
    let planes = [plane([1.0, 0.0, 0.0], 0.0), plane([0.0, 0.0, 1.0], 0.0)];
    let c = cut(&whole, &planes);
    assert_eq!(c.rest.room(), whole.room());
    near(area(&c.open.unwrap()), 1.0);
    near(area(&c.rest), 6.0 - 0.5 - 1.0);
}

#[test]
fn what_is_hollow_shows_its_wall() {
    let pipe = tube(1.0, 0.5, 0.4, 0.0);
    let across = cut(&pipe, &[plane([0.0, 1.0, 0.0], 0.1)]);
    near(area(&across.open.unwrap()), std::f32::consts::PI * 0.09);
    let along = cut(&pipe, &[plane([0.0, 0.0, 1.0], 0.0)]);
    near(area(&along.open.unwrap()), 0.2);
}

#[test]
fn a_body_with_another_left_out_shows_a_wall_as_well() {
    let box_ = walled(
        &cube([1.0, 1.0, 1.0], 0.0),
        &cube([0.8, 0.8, 0.8], 0.0),
        Place::STILL,
    );
    let c = cut(&box_, &[plane([0.0, 0.0, 1.0], 0.0)]);
    near(area(&c.open.unwrap()), 1.0 - 0.64);
}

#[test]
fn a_cut_beside_the_body_changes_nothing_and_one_before_it_leaves_nothing() {
    let whole = ball(0.5);
    let beside = cut(&whole, &[plane([1.0, 0.0, 0.0], 0.6)]);
    assert!(Arc::ptr_eq(&whole, &beside.rest) && beside.open.is_none());
    let before = cut(&whole, &[plane([1.0, 0.0, 0.0], -0.6)]);
    assert!(before.rest.faces.is_empty() && before.open.is_none());
}

// Seen from the open side only the flat face is there, without a hole anywhere.
#[test]
fn no_light_falls_through_the_flat_face() {
    for (whole, way) in [
        (ball(0.5), [0.3, 0.1, 0.9]),
        (tube(0.9, 0.4, 0.2, 0.05), [0.4, 0.7, 0.6]),
    ] {
        let c = cut(&whole, &[plane(way, 0.02)]);
        let thing = |mesh, tone| Thing {
            mesh,
            place: Place::STILL,
            skin: Skin {
                tone,
                glow: 1.0,
                rough: 1.0,
                ..Skin::default()
            },
            then: None,
        };
        let scene = Scene {
            things: vec![
                thing(c.rest, [1.0, 0.0, 0.0]),
                thing(c.open.unwrap(), [0.0, 1.0, 0.0]),
            ],
            eye: Eye {
                near: 0.0,
                ..Eye::default()
            },
            ..Scene::default()
        };
        let (n, p) = (300, picture(&scene, 300, 300));
        let green = |x: usize, y: usize| p[(y * n + x) * 4 + 1] > 200;
        let red = |x: usize, y: usize| p[(y * n + x) * 4] > 60;
        // A red spot with green ones all around it would be a hole.
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let around = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                let hole = red(x, y) && around.iter().all(|(x, y)| green(*x, *y));
                assert!(!hole, "a hole at {x}, {y}");
            }
        }
    }
}
