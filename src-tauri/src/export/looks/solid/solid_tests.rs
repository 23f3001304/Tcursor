use super::shapes::*;
use super::*;
use std::sync::Arc;

pub fn hex(h: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| (h >> s & 255) as f32 / 255.0)
}

pub fn skin(tone: u32, rough: f32) -> Skin {
    Skin {
        tone: hex(tone),
        rough,
        ..Skin::default()
    }
}

pub fn thing(mesh: Arc<Mesh>, at: [f32; 3], skin: Skin) -> Thing {
    Thing {
        mesh,
        place: Place::at(at),
        skin,
        then: None,
    }
}

pub fn scene(things: Vec<Thing>) -> Scene {
    Scene {
        things,
        ..Scene::default()
    }
}

// A little of everything: round and flat bodies, glass, light, a picture and a floor.
pub fn mixed() -> Scene {
    let glass = Skin {
        alpha: 0.4,
        coat: 1.0,
        ..skin(0xff5a7a, 0.1)
    };
    let metal = Skin {
        metal: 1.0,
        ..skin(0xf2b84b, 0.2)
    };
    let light = Skin {
        glow: 1.6,
        ..skin(0xffb020, 0.5)
    };
    let dots = (0..64u32)
        .flat_map(|i| [255, (i * 4) as u8, 90, if i % 9 == 0 { 0 } else { 255 }])
        .collect();
    let card_skin = Skin {
        picture: Picture::new([8, 8], dots).map(Arc::new),
        holes: true,
        ..Skin::default()
    };
    let mut s = scene(vec![
        thing(
            cube([0.3, 0.3, 0.3], 0.05),
            [-0.3, 0.15, 0.0],
            skin(0xff4530, 0.6),
        ),
        thing(ball(0.15), [0.05, 0.15, 0.1], metal),
        thing(ball(0.18), [0.2, 0.18, 0.3], glass),
        thing(ring(0.1, 0.03), [-0.05, 0.42, 0.0], light),
        thing(
            card(0.3, 0.3, 0.02, 0.04, 0.005),
            [0.3, 0.4, -0.1],
            card_skin,
        ),
    ]);
    s.eye = Eye {
        turn: -20.0,
        tip: 18.0,
        at: [0.0, 0.25, 0.0],
        ..Eye::default()
    };
    s.ground = Some(Ground::default());
    s
}

pub fn pixel(p: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * w + x) * 4;
    [p[i], p[i + 1], p[i + 2], p[i + 3]]
}

// The colour in the middle of a flat card with this skin.
fn face(s: Skin, turn: f32) -> [u8; 4] {
    let mut s = scene(vec![thing(card(0.8, 0.8, 0.05, 0.0, 0.0), [0.0; 3], s)]);
    s.eye.turn = turn;
    pixel(&picture(&s, 33, 33), 33, 16, 16)
}

#[test]
fn a_colour_stays_the_one_that_was_asked_for() {
    for tone in [
        0xff4530, 0x2f6bff, 0x18b67a, 0xffffff, 0x808080, 0xffc9a3, 0x1d1a22,
    ] {
        for turn in [-25.0, 0.0, 15.0] {
            let got = face(skin(tone, 0.7), turn);
            assert_eq!(got[3], 255);
            for c in 0..3 {
                let off = got[c] as i32 - (tone >> (16 - c * 8) & 255) as i32;
                assert!(off.abs() <= 26, "{tone:06x} at {turn} became {got:?}");
            }
        }
    }
}

#[test]
fn something_that_glows_shows_its_own_colour_from_everywhere() {
    let own = |turn| {
        face(
            Skin {
                glow: 1.0,
                ..skin(0x2f6bff, 0.6)
            },
            turn,
        )
    };
    assert_eq!(own(0.0), own(50.0));
    let got = own(0.0);
    assert!(
        (0..3).all(|c| (got[c] as i32 - (0x2f6bff >> (16 - c * 8) & 255)).abs() < 12),
        "{got:?}"
    );
}

#[test]
fn opacity_lies_in_the_colours() {
    let p = picture(&mixed(), 160, 160);
    assert_eq!(p.len(), 160 * 160 * 4);
    assert!(p.chunks_exact(4).all(|c| c[..3].iter().all(|v| *v <= c[3])));
    let some = p
        .chunks_exact(4)
        .filter(|c| (40..215).contains(&c[3]))
        .count();
    assert!(some > 300, "{some}");
}

#[test]
fn a_floor_is_only_seen_where_a_shadow_falls() {
    let mut s = scene(vec![thing(
        cube([0.3, 0.3, 0.3], 0.02),
        [0.0, 0.15, 0.0],
        skin(0xffffff, 0.6),
    )]);
    s.eye = Eye {
        tip: 40.0,
        zoom: 0.6,
        ..Eye::default()
    };
    let bare = picture(&s, 200, 200);
    s.ground = Some(Ground::default());
    let with = picture(&s, 200, 200);
    assert_eq!(pixel(&bare, 200, 128, 95)[3], 0);
    assert!(
        pixel(&with, 200, 128, 95)[3] > 40,
        "{:?}",
        pixel(&with, 200, 128, 95)
    );
    assert_eq!(pixel(&with, 200, 5, 100)[3], 0);
    // Nothing is cut off at the edge of the picture.
    let edge = (0..200).flat_map(|i| [(i, 0), (i, 199), (0, i), (199, i)]);
    assert!(edge
        .into_iter()
        .all(|(x, y)| pixel(&with, 200, x, y)[3] < 4));
    s.lamp.shade = 0.0;
    assert_eq!(pixel(&picture(&s, 200, 200), 200, 128, 95), [0; 4]);
}

#[test]
fn holes_in_a_picture_are_holes_in_the_body() {
    let own = |holes| {
        let p = Picture::new([1, 1], vec![255, 0, 0, 0]).map(Arc::new);
        face(
            Skin {
                picture: p,
                holes,
                ..skin(0x2f6bff, 0.7)
            },
            0.0,
        )
    };
    assert_eq!(own(true), [0; 4]);
    assert!(own(false)[2] > 200 && own(false)[3] == 255);
}

#[test]
fn a_picture_lies_upright_on_a_card() {
    let data = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 255, 255],
    ]
    .concat();
    let p = Picture::new([2, 2], data).map(Arc::new);
    let s = scene(vec![thing(
        card(0.8, 0.8, 0.02, 0.0, 0.0),
        [0.0; 3],
        Skin {
            picture: p,
            glow: 1.0,
            ..Skin::default()
        },
    )]);
    let got = picture(&s, 100, 100);
    let most = |x, y| (0..3).max_by_key(|c| pixel(&got, 100, x, y)[*c]).unwrap();
    assert_eq!((most(30, 30), most(70, 30), most(30, 70)), (0, 1, 2));
}

#[test]
fn a_light_has_a_halo() {
    let own = |glow| {
        let s = scene(vec![thing(
            ball(0.2),
            [0.0; 3],
            Skin {
                glow,
                ..skin(0xffb020, 0.5)
            },
        )]);
        pixel(&picture(&s, 120, 120), 120, 60, 30)
    };
    assert_eq!(own(1.0)[3], 0);
    assert!(own(2.5)[0] > 8, "{:?}", own(2.5));
}

// Draws a few scenes into the folder that TCURSOR_SHEET names.
#[test]
#[ignore]
fn draw_pictures_to_look_at() {
    let Ok(to) = std::env::var("TCURSOR_SHEET") else {
        return;
    };
    let edges = shapes::tests::letters("Tide&8", 1.0);
    let mut word = scene(vec![thing(
        pull(&edges, 0.24, 0.045),
        [0.0, 0.36, 0.0],
        Skin {
            coat: 0.6,
            ..skin(0xff4530, 0.45)
        },
    )]);
    word.eye = Eye {
        zoom: 0.44,
        turn: -24.0,
        tip: 14.0,
        at: [0.0, 0.3, 0.0],
        ..Eye::default()
    };
    word.ground = Some(Ground::default());
    for (name, s) in [("mixed", mixed()), ("word", word)] {
        let t = std::time::Instant::now();
        let p = picture(&s, 1200, 800);
        println!("{name}: {:.1} ms", t.elapsed().as_secs_f32() * 1e3);
        let over = |c: &[u8]| {
            [0, 1, 2].map(|i| (c[i] as u32 + 240 * (255 - c[3] as u32) / 255).min(255) as u8)
        };
        let flat: Vec<u8> = p.chunks_exact(4).flat_map(over).collect();
        let file = std::fs::File::create(format!("{to}/solid-{name}.png")).unwrap();
        let mut e = png::Encoder::new(file, 1200, 800);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&flat).unwrap();
    }
}
