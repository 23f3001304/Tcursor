use super::draw::outline::{around, outline, shell, Edge};
use super::spot::widest;
use super::*;
use crate::export::looks::ink::letters::fonts::{face, Font};
use crate::export::looks::ink::letters::text::Text;

fn cell(c: char, grain: u8) -> Cell {
    Cell {
        glyph: face(Font::Rounded, 780).glyph(c).unwrap(),
        grain,
        picture: false,
    }
}

fn cells(letters: &str, grain: u8) -> HashMap<Key, Cell> {
    let all = letters.chars().map(|c| cell(c, grain));
    all.map(|c| (c.key(), c)).collect()
}

#[test]
fn larger_letters_are_kept_more_finely() {
    let all = [20.0, 60.0, 150.0, 300.0, 700.0, 2000.0].map(grain);
    assert_eq!(all, [0, 1, 2, 3, 4, 5]);
    assert_eq!(picture_grain(5000.0), 4);
    // A letter is never drawn much larger than it is kept, or its corners would go round.
    for px in 10..=600 {
        assert!(
            px as f32 <= GRAINS[grain(px as f32) as usize].em * 1.7,
            "{px}"
        );
    }
}

// How far off the edge of a round letter is in its picture, in ems, where it is worst.
fn off(nth: u8) -> f32 {
    let (c, g) = (cell('o', nth), GRAINS[nth as usize]);
    let s = sheet(&HashMap::from([(c.key(), c)]));
    let place = s.at[&c.key()];
    let read = |[x, y]: [f32; 2]| {
        let at = [
            place.on[0] + x - place.frame[0] * g.em - 0.5,
            place.on[1] + y - place.frame[1] * g.em - 0.5,
        ];
        let (i, k) = (at.map(|v| v.floor()), at.map(|v| v.fract()));
        let one = |x: f32, y: f32| s.atlas.data[y as usize * WIDE as usize + x as usize] as f32;
        let row = |y: f32| one(i[0], y) * (1.0 - k[0]) + one(i[0] + 1.0, y) * k[0];
        let v = row(i[1]) * (1.0 - k[1]) + row(i[1] + 1.0) * k[1];
        (v - 127.5).abs() / 255.0 * 2.0 * g.reach / g.em
    };
    let all = outline(&c.glyph, g.em);
    all.iter().map(|e| read(e[0])).fold(0.0, f32::max)
}

#[test]
fn a_letter_larger_than_the_picture_has_round_edges() {
    // On one that is ten times as high as a full HD picture the edge is off by no more than a pixel or so.
    let (fine, coarse) = (off(5), off(4));
    assert!(fine * 10_000.0 < 1.0, "{fine}");
    assert!(coarse > fine * 3.0, "{coarse} {fine}");
}

#[test]
fn letters_do_not_lie_on_each_other_in_the_atlas() {
    let s = sheet(&cells(
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz",
        2,
    ));
    let all: Vec<[f32; 4]> = s.at.values().map(|p| p.on).collect();
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            let apart = a[0] >= b[2] || b[0] >= a[2] || a[1] >= b[3] || b[1] >= a[3];
            assert!(apart, "{a:?} {b:?}");
        }
    }
}

#[test]
fn the_same_letters_are_drawn_only_once() {
    // Tests that run at the same moment fill the same store and may push a sheet out in between.
    let same = || Arc::ptr_eq(&sheet(&cells("once", 1)), &sheet(&cells("ecno", 1)));
    assert!((0..20).any(|_| same()));
    let a = sheet(&cells("once", 1));
    assert_ne!(a.atlas.id, sheet(&cells("one", 1)).atlas.id);
    assert_ne!(a.atlas.id, sheet(&cells("once", 2)).atlas.id);
}

#[test]
fn too_many_large_letters_get_a_coarser_grain() {
    let face = face(Font::Rounded, 780);
    let all = (0x21u32..0x250).filter_map(char::from_u32);
    let all = all.filter_map(|c| face.glyph(c)).map(|glyph| Cell {
        glyph,
        ..cell('a', 4)
    });
    let all: HashMap<Key, Cell> = all.map(|c| (c.key(), c)).collect();
    let s = sheet(&all);
    assert_eq!(s.at.len(), all.len());
    assert!(s.atlas.size.1 <= HIGH);
    // Smaller letters beside them stay as they are.
    let small = cell('b', 1);
    let huge = (0x21u32..0x7f)
        .filter_map(char::from_u32)
        .map(|c| cell(c, 5));
    let s = sheet(&huge.chain([small]).map(|c| (c.key(), c)).collect());
    let place = s.at[&small.key()];
    let em = (place.on[2] - place.on[0]) / (place.frame[2] - place.frame[0]);
    assert!((em - GRAINS[1].em).abs() < 0.5, "{em}");
}

#[test]
fn the_middle_value_lies_on_the_edge_of_the_letter() {
    let c = cell('I', 2);
    let s = sheet(&HashMap::from([(c.key(), c)]));
    let place = s.at[&c.key()];
    let em = GRAINS[2].em;
    let row = place.on[1] + (-0.35 - place.frame[1]) * em;
    let at = |x: f32| {
        let x = place.on[0] + (x - place.frame[0]) * em;
        s.atlas.data[row as usize * WIDE as usize + x as usize]
    };
    let [x0, _, x1, _] = c.glyph.ink;
    assert!(at((x0 + x1) / 2.0) > 180);
    assert!(at(x0 - 0.03) < 118 && at(x0 + 0.03) > 138);
    assert!(at(x1 - 0.03) > 138 && at(x1 + 0.03) < 118);
}

#[test]
fn edges_inside_of_the_ink_are_left_out() {
    // Two boxes that lie on each other, both drawn the same way round.
    let boxed = |x: f32, y: f32| {
        let (x1, y1) = (x + 10.0, y + 10.0);
        let p = [[x, y], [x1, y], [x1, y1], [x, y1]];
        (0..4).map(move |i| [p[i], p[(i + 1) % 4]])
    };
    let all: Vec<_> = boxed(0.0, 0.0).chain(boxed(5.0, 2.0)).collect();
    assert_eq!(around(&all, [7.0, 5.0]).abs(), 2);
    let long = |all: &[Edge]| -> f32 {
        let one = |[a, b]: &Edge| (a[0] - b[0]).hypot(a[1] - b[1]);
        all.iter().map(one).sum()
    };
    assert!((long(&shell(&all)) - 54.0).abs() < 0.01);
}

#[test]
fn curves_become_straight_pieces_that_close() {
    let c = cell('o', 2);
    let all = outline(&c.glyph, 128.0);
    let (x, y) = all.iter().fold((0.0, 0.0), |s, [a, b]| {
        (s.0 + b[0] - a[0], s.1 + b[1] - a[1])
    });
    assert!(all.len() > 30 && x.abs() < 0.01 && y.abs() < 0.01);
}

#[test]
fn the_widest_place_of_a_letter_lies_in_its_ink() {
    let g = cell('l', 0).glyph;
    let [x, y, r] = widest(&g).unwrap();
    assert!(x > g.ink[0] && x < g.ink[2] && y > g.ink[1] && y < g.ink[3]);
    assert!((r - (g.ink[2] - g.ink[0]) / 2.0).abs() < 0.02, "{r}");
}

// The one letter of a text that is drawn from several glyphs of a font.
fn made(words: &str) -> Glyph {
    let text = Text::new(crate::export::looks::ink::kit::HEAD, words);
    text.pieces
        .first()
        .map_or_else(|| text.signs[0].glyph, |p| p.glyph)
}

#[test]
fn an_emoji_is_kept_with_its_colours_and_as_a_shape() {
    let glyph = made("\u{2764}\u{fe0f}");
    if !glyph.coloured() {
        return;
    }
    let shape = Cell {
        glyph,
        ..cell('a', 2)
    };
    let picture = Cell {
        picture: true,
        ..shape
    };
    let s = sheet(&[shape, picture].map(|c| (c.key(), c)).into());
    let texel = |key: Key, [x, y]: [f32; 2]| {
        let (p, em) = (s.at[&key], GRAINS[2].em);
        let at = |i: usize, v: f32| (p.on[i] + (v - p.frame[i]) * em) as usize;
        at(1, y) * WIDE as usize + at(0, x)
    };
    let [x, y, r] = widest(&glyph).unwrap();
    assert!(r > 0.2, "{r}");
    assert!(s.atlas.data[texel(shape.key(), [x, y])] > 200);
    let i = texel(picture.key(), [x, y]) * 4;
    let [red, green, blue, full] = s.atlas.pictures.data[i..i + 4] else {
        panic!()
    };
    assert!(full == 255 && red > 180 && green < 120 && blue < 120);
    assert_eq!(s.atlas.pictures.data[3], 0);
}

#[test]
fn letters_that_hang_together_have_one_edge() {
    let glyph = made("\u{0633}\u{0644}\u{0645}");
    if !glyph.made() || glyph.parts().len() < 3 {
        return;
    }
    let long = |all: &[Edge]| -> f32 {
        all.iter()
            .map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]))
            .sum()
    };
    let all = outline(&glyph, 128.0);
    let around: Vec<Edge> = shell(&all);
    assert!(
        long(&around) < long(&all) * 0.97,
        "{} {}",
        long(&around),
        long(&all)
    );
    let c = Cell {
        glyph,
        ..cell('a', 4)
    };
    assert!(c.frame()[2] < WIDE as i32);
}

#[test]
fn a_very_long_joined_word_only_makes_itself_coarser() {
    let long = Glyph {
        ink: [0.0, -0.7, 9.0, 0.2],
        ..made("\u{0633}\u{0644}\u{0645}")
    };
    let wide = Cell {
        glyph: long,
        ..cell('a', 4)
    };
    let s = sheet(&[wide, cell('b', 4)].map(|c| (c.key(), c)).into());
    let em = |key: Key| {
        let p = s.at[&key];
        (p.on[2] - p.on[0]) / (p.frame[2] - p.frame[0])
    };
    assert!((em(cell('b', 4).key()) - GRAINS[4].em).abs() < 0.5);
    assert!(em(wide.key()) < 260.0);
}
