use super::super::super::draw::{part, Window};
use super::super::super::shapes::{ball, cube};
use super::super::super::tests::{hex, pixel, scene, skin, thing};
use super::super::super::{Cove, Eye, Focus, Grain, Ground, Scene, Skin, Thing};

const SIDE: usize = 240;

fn studio(things: Vec<Thing>, mirror: f32) -> Scene {
    Scene {
        eye: Eye {
            tip: 14.0,
            near: 0.3,
            at: [0.0, 0.12, 0.0],
            ..Eye::default()
        },
        ground: Some(Ground {
            cove: Some(Cove {
                tone: hex(0xe6e3dd),
                mirror,
            }),
            ..Ground::default()
        }),
        ..scene(things)
    }
}

fn picture(s: &Scene, w: usize, h: usize) -> Vec<u8> {
    let on = Window {
        from: [0, 0],
        of: [w, h],
        fades: false,
    };
    part(s, w, h, on)
}

fn bright(p: &[u8], x: usize, y: usize) -> i32 {
    pixel(p, SIDE, x, y)[..3].iter().map(|v| *v as i32).sum()
}

fn spot(s: &Scene, p: [f32; 3]) -> [usize; 2] {
    s.eye.spot(p, SIDE, SIDE).unwrap().map(|v| v as usize)
}

#[test]
fn an_empty_studio_has_no_line_between_its_floor_and_its_wall() {
    let p = picture(&studio(vec![], 0.0), SIDE, SIDE);
    assert!((0..SIDE * SIDE).all(|i| p[i * 4 + 3] == 255));
    for x in [20, SIDE / 2, SIDE - 20] {
        let far = |y: usize| (bright(&p, x, y) - bright(&p, x, y - 1)).abs();
        let most = (1..SIDE).map(far).max().unwrap();
        assert!(most <= 9, "a step of {most}");
    }
}

#[test]
fn the_floor_is_darkest_where_something_stands_on_it() {
    let on = |high: f32| {
        let s = studio(
            vec![thing(ball(0.12), [0.0, high, 0.0], skin(0xffffff, 0.6))],
            0.0,
        );
        let [x, y] = spot(&s, [0.0, 0.0, 0.05]);
        let p = picture(&studio(s.things.clone(), 0.0), SIDE, SIDE);
        let own = picture(&studio(vec![], 0.0), SIDE, SIDE);
        bright(&own, x, y) - bright(&p, x, y)
    };
    let (stands, flies) = (on(0.12), on(0.45));
    assert!(stands > 90 && flies < stands / 2, "{stands} and {flies}");
}

#[test]
fn a_brand_colour_stays_itself_in_the_studio() {
    for tone in [0xee4a22, 0x1d47d8, 0x1fa463] {
        let s = studio(
            vec![thing(
                cube([0.3; 3], 0.005),
                [0.0, 0.15, 0.0],
                skin(tone, 0.6),
            )],
            0.3,
        );
        let p = picture(&s, SIDE, SIDE);
        let [x, y] = spot(&s, [0.0, 0.18, 0.15]);
        let (own, seen) = (hex(tone).map(|v| v * 255.0), pixel(&p, SIDE, x, y));
        for i in 0..3 {
            assert!(
                (own[i] - seen[i] as f32).abs() < 34.0,
                "{own:?} became {seen:?}"
            );
        }
    }
}

#[test]
fn a_satin_floor_shows_the_things_that_stand_on_it() {
    let red = |mirror: f32| {
        let s = studio(
            vec![thing(
                cube([0.3; 3], 0.005),
                [0.0, 0.15, 0.0],
                skin(0xff0000, 0.6),
            )],
            mirror,
        );
        let p = picture(&s, SIDE, SIDE);
        let [x, y] = spot(&s, [0.0, 0.0, 0.32]);
        let c = pixel(&p, SIDE, x, y);
        c[0] as i32 - c[2] as i32
    };
    assert!(red(1.0) > red(0.0) + 12, "{} and {}", red(1.0), red(0.0));
}

#[test]
fn a_grain_goes_with_its_body() {
    let stone = Skin {
        grain: Grain::Stone,
        ..skin(0xb9b2a5, 0.7)
    };
    let at = |x: f32, zoom: f32| {
        let mut s = studio(
            vec![thing(cube([0.5; 3], 0.0), [x, 0.25, 0.0], stone.clone())],
            0.0,
        );
        s.eye.zoom = zoom;
        (picture(&s, SIDE, SIDE), s)
    };
    let row = |(p, s): (Vec<u8>, Scene), x: f32| -> Vec<i32> {
        let on = (0..24).map(|i| spot(&s, [x + (i as f32 - 12.0) * 0.013, 0.2, 0.25]));
        on.map(|[x, y]| bright(&p, x, y)).collect()
    };
    let far = |a: &[i32], b: &[i32]| -> i32 {
        a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<i32>() / a.len() as i32
    };
    let here = row(at(0.0, 1.0), 0.0);
    let there = row(at(0.05, 1.0), 0.05);
    assert!(
        here.iter().max().unwrap() - here.iter().min().unwrap() > 20,
        "{here:?}"
    );
    assert!(far(&here, &there) < 16, "{here:?} and {there:?}");
}

#[test]
fn the_wall_takes_nothing_from_the_soft_edge_before_it() {
    let table = thing(
        cube([0.6, 0.03, 0.6], 0.01),
        [0.0, 0.3, 0.0],
        skin(0xffffff, 0.6),
    );
    let mut s = studio(vec![table], 0.0);
    s.ground = Some(Ground {
        cove: Some(Cove {
            tone: hex(0x0f2a22),
            mirror: 0.0,
        }),
        ..Ground::default()
    });
    let [x, y] = s.eye.spot([0.0, 0.315, -0.3], 1080, 1080).unwrap();
    let near = Window {
        from: [x, y].map(|v| v as i32 - SIDE as i32 / 2),
        of: [1080, 1080],
        fades: false,
    };
    let plain = part(&s, SIDE, SIDE, near);
    s.focus = Some(Focus {
        at: [0.0, 0.3, 0.0],
        deep: 0.15,
        much: 1.0,
    });
    let soft = part(&s, SIDE, SIDE, near);
    for x in (0..SIDE).step_by(24) {
        let edge = (0..SIDE).find(|y| bright(&plain, x, *y) > 300).unwrap();
        // The edge itself spreads over ten pixels.
        for up in 13..40 {
            let y = edge - up;
            let off = (bright(&soft, x, y) - bright(&plain, x, y)).abs();
            assert!(off <= 9, "{off} at {up} over the edge");
        }
    }
}
