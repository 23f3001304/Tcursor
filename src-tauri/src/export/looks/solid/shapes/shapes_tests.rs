use super::super::model::is_closed;
use super::super::place::{cross, dot, long, sub, Place};
use super::super::scene::Mesh;
use super::*;
use ab_glyph::{Font, FontRef, OutlineCurve, Point};
use std::sync::Arc;

const FONT: &[u8] = include_bytes!("../../../../../assets/fonts/GoogleSansFlex-Bold.ttf");

// Letters as outlines, `size` high, with their middle at 0.
pub fn letters(text: &str, size: f32) -> Vec<[[f32; 2]; 2]> {
    let f = FontRef::try_from_slice(FONT).unwrap();
    let k = size / f.units_per_em().unwrap();
    let (mut x, mut out) = (0.0, vec![]);
    for id in text.chars().map(|c| f.glyph_id(c)) {
        for c in f.outline(id).map(|o| o.curves).unwrap_or_default() {
            let p = |p: Point| [(p.x + x) * k, -p.y * k];
            let (a, b, c) = match c {
                OutlineCurve::Line(a, b) => (p(a), p(b), p(b)),
                OutlineCurve::Quad(a, b, c) => (p(a), p(b), p(c)),
                OutlineCurve::Cubic(..) => unreachable!("the font has no such curves"),
            };
            let n = if b == c { 1 } else { 8 };
            let at = |i: usize| match i {
                i if i == n => c,
                i => {
                    let (t, u) = (i as f32 / n as f32, 1.0 - i as f32 / n as f32);
                    [0, 1].map(|k| u * u * a[k] + 2.0 * u * t * b[k] + t * t * c[k])
                }
            };
            out.extend((0..n).map(|i| [at(i), at(i + 1)]).filter(|e| e[0] != e[1]));
        }
        x += f.h_advance_unscaled(id);
    }
    let half = x * k / 2.0;
    out.iter()
        .map(|e| e.map(|p| [p[0] - half, p[1] + size * 0.36]))
        .collect()
}

fn round_ones() -> Vec<(&'static str, Arc<Mesh>)> {
    let line = [[0.0, -0.5], [0.3, -0.4], [0.2, 0.1], [0.0, 0.5]];
    let way = [
        [0.0, 0.0, 0.0],
        [0.4, 0.3, 0.1],
        [0.8, 0.0, 0.5],
        [0.1, 0.6, 0.9],
    ];
    vec![
        ("cube", cube([1.0, 0.6, 0.4], 0.1)),
        ("sharp cube", cube([1.0, 0.6, 0.4], 0.0)),
        ("ball", ball(0.5)),
        ("capsule", capsule(1.0, 0.2)),
        ("tube", tube(1.0, 0.4, 0.0, 0.05)),
        ("pipe", tube(1.0, 0.4, 0.3, 0.02)),
        ("cone", cone(1.0, 0.4, 0.0, 0.05)),
        ("cut cone", cone(1.0, 0.4, 0.2, 0.0)),
        ("ring", ring(0.4, 0.1)),
        ("turned", turned(&line, true)),
        ("turned with edges", turned(&line, false)),
        ("bent card", bent([1.0, 0.6, 0.02], 0.05, 90.0)),
        ("bent out", bent([1.0, 0.6, 0.04], 0.0, -200.0)),
        (
            "with a wall",
            walled(
                &cube([1.0, 0.6, 0.4], 0.1),
                &cube([0.9, 0.5, 0.3], 0.05),
                Place::STILL,
            ),
        ),
        ("along", tube_along(&way, [0.1, 0.02], false)),
        (
            "along and back",
            tube_along(
                &[
                    [0.6, 0.0, 0.0],
                    [0.0, 0.1, 0.6],
                    [-0.6, 0.0, 0.0],
                    [0.0, 0.3, -0.6],
                ],
                [0.05; 2],
                true,
            ),
        ),
    ]
}

fn sound(name: &str, m: &Mesh) {
    assert!(m.sound(), "{name}: a corner is missing");
    let all = m.points.iter().chain(&m.normals).flatten();
    assert!(
        all.chain(m.uv.iter().flatten()).all(|v| v.is_finite()),
        "{name}: no number"
    );
}

#[test]
fn a_shape_has_no_hole_and_looks_to_the_outside() {
    for (name, m) in round_ones() {
        sound(name, &m);
        assert!(m.closed && is_closed(&m.points, &m.faces), "{name} is open");
        for f in &m.faces {
            let [a, b, c] = f.map(|i| m.points[i as usize]);
            let flat = cross(sub(b, a), sub(c, a));
            for i in f {
                let n = m.normals[*i as usize];
                assert!(
                    (long(n) - 1.0).abs() < 1e-3,
                    "{name}: a normal of {}",
                    long(n)
                );
                assert!(
                    dot(n, flat) > -1e-4 * long(flat).sqrt(),
                    "{name} looks inwards"
                );
            }
        }
    }
}

#[test]
fn a_shape_has_the_size_that_was_asked_for() {
    let size = |m: &Mesh| {
        let [lo, hi] = m.room();
        [0, 1, 2].map(|i| ((hi[i] - lo[i]) * 100.0).round() as i32)
    };
    assert_eq!(size(&cube([1.0, 0.6, 0.4], 0.1)), [100, 60, 40]);
    assert_eq!(size(&ball(0.5)), [100, 100, 100]);
    assert_eq!(size(&capsule(1.0, 0.2)), [40, 100, 40]);
    assert_eq!(size(&tube(1.0, 0.4, 0.2, 0.1)), [80, 100, 80]);
    assert_eq!(size(&cone(1.0, 0.4, 0.1, 0.0)), [80, 100, 80]);
    assert_eq!(size(&ring(0.4, 0.1)), [100, 20, 100]);
    assert_eq!(size(&card(0.7, 1.4, 0.1, 0.1, 0.03)), [70, 140, 10]);
}

#[test]
fn a_shape_with_the_same_numbers_is_not_made_again() {
    assert!(Arc::ptr_eq(&ball(0.123), &ball(0.123)));
    assert!(!Arc::ptr_eq(&ball(0.123), &ball(0.124)));
    assert!(Arc::ptr_eq(
        &pull(&letters("a", 1.0), 0.2, 0.01),
        &pull(&letters("a", 1.0), 0.2, 0.01)
    ));
}

#[test]
fn numbers_that_make_no_sense_still_give_a_sound_shape() {
    let odd = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1.0,
        0.0,
        1e-30,
        1e30,
        0.3,
    ];
    for a in odd {
        for b in odd {
            for m in [
                cube([a, b, 0.5], b),
                ball(a),
                capsule(a, b),
                tube(a, b, a, b),
                cone(a, b, a, 0.1),
                cone(1.0, b, 0.0, a),
                ring(a, b),
                card(a, b, 0.1, a, b),
                pull(
                    &[
                        [[a, b], [1.0, 0.0]],
                        [[1.0, 0.0], [0.0, 1.0]],
                        [[0.0, 1.0], [a, b]],
                    ],
                    a,
                    b,
                ),
                turned(&[[a, b], [b, a], [0.2, 0.4], [a, a]], true),
                turned(&[[a, b], [b, a], [0.2, 0.4]], false),
                tube_along(&[[a, b, a], [b, a, 0.0], [0.0; 3], [0.0; 3]], [a, b], true),
                tube_along(&[[a, b, a], [0.0; 3]], [a, b], false),
            ] {
                sound(&format!("{a} {b}"), &m);
            }
        }
    }
    for n in 0..3 {
        let line = [[0.1, 0.0], [0.2, 0.5], [0.0, 1.0]];
        sound("short line", &turned(&line[..n], true));
        sound(
            "short way",
            &tube_along(&[[0.0; 3], [1.0; 3], [2.0; 3]][..n], [0.1; 2], false),
        );
    }
}

#[test]
fn a_tube_along_a_line_keeps_its_thickness() {
    let m = tube_along(
        &[[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
        [0.1, 0.1],
        false,
    );
    let far = m.points.iter().map(|p| p[2].abs()).fold(0.0, f32::max);
    assert!((far - 0.1).abs() < 0.002, "{far}");
}

#[test]
fn three_points_make_an_arc() {
    let r = std::f32::consts::FRAC_1_SQRT_2;
    let line = [[-r, r, 0.0], [0.0, 1.0, 0.0], [r, r, 0.0]];
    let m = tube_along(&line, [0.01, 0.01], false);
    // Every point of the tube is near the circle that the three points lie on.
    let off = m
        .points
        .iter()
        .map(|p| (p[0].hypot(p[1]) - 1.0).abs())
        .fold(0.0, f32::max);
    assert!(off < 0.03, "{off}");
}
