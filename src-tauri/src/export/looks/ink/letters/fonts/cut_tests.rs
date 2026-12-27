use super::super::{face, Font, FLEX, FLEX_MORE};
use super::*;

fn axes(weight: f32, width: f32) -> Axes {
    Axes {
        weight,
        width,
        slant: 0.0,
        round: 0.0,
    }
}

#[test]
fn a_cut_remembers_its_axes() {
    for (weight, width, slant, round) in [
        (1.0, 25.0, 0.0, 0.0),
        (430.0, 100.0, 4.0, 0.4),
        (1000.0, 151.0, 10.0, 1.0),
    ] {
        let a = Axes {
            weight,
            width,
            slant,
            round,
        };
        let b = Cut::of(a).axes();
        assert!((a.weight - b.weight).abs() <= 1.0, "{a:?} {b:?}");
        assert!((a.width - b.width).abs() <= 0.13, "{a:?} {b:?}");
        assert!((a.slant - b.slant).abs() <= 0.25, "{a:?} {b:?}");
        assert!((a.round - b.round).abs() <= 0.04, "{a:?} {b:?}");
        assert!(!Cut::of(a).plain() && Cut::of(a).0 >> CUT_BITS == 0);
    }
}

#[test]
fn letters_really_get_wider_and_heavier() {
    let o = |a: Axes| face(Font::Flex(Cut::of(a)), 500).glyph('o').unwrap();
    let (thin, usual, wide) = (
        o(axes(400.0, 40.0)),
        o(axes(400.0, 100.0)),
        o(axes(400.0, 150.0)),
    );
    assert!(thin.wide < usual.wide * 0.75 && wide.wide > usual.wide * 1.15);
    assert!(o(axes(1000.0, 100.0)).wide > usual.wide);
    let again = usual.recut(axes(400.0, 150.0));
    assert_eq!((again.cut, again.id), (wide.cut, wide.id));
    assert!((again.wide - wide.wide).abs() < 1e-4);
    assert!(again.ink[2] > usual.ink[2]);
}

#[test]
fn letters_of_the_whole_of_europe_come_from_the_variable_font() {
    let all = face(Font::Flex(Cut::of(axes(700.0, 60.0))), 700);
    for c in "AZazÄßéŁőşčñ0189&%€.,!?'".chars() {
        let g = all.glyph(c).unwrap_or_else(|| panic!("no {c}"));
        assert!([FLEX, FLEX_MORE].contains(&(g.file as usize)), "{c}");
    }
    // Others help out, and have only the cut they have.
    let g = all.glyph('語').unwrap();
    assert!(g.cut.plain());
    assert_eq!(g.recut(axes(100.0, 30.0)), g);
}
