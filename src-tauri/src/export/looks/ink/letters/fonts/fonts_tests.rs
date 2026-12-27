use super::*;
use ab_glyph::Font as _;

#[test]
fn all_four_fonts_have_the_letters_of_europe() {
    for font in FONTS {
        for weight in [500, 780] {
            let face = face(font, weight);
            for c in "AZazÄßéŁőşčñ0189&%€.,!?'".chars() {
                let g = face
                    .glyph(c)
                    .unwrap_or_else(|| panic!("{font:?} has no {c}"));
                assert!(g.wide > 0.1 && !g.empty(), "{font:?} {c}");
            }
        }
    }
}

#[test]
fn the_bundled_fonts_are_the_rounded_ones() {
    assert_eq!(
        face(Font::Rounded, 780).glyph('a').unwrap().file as usize,
        BOLD
    );
    assert_eq!(
        face(Font::Rounded, 500).glyph('a').unwrap().file as usize,
        MEDIUM
    );
    let wide = |w| face(Font::Rounded, w).glyph('m').unwrap().wide;
    assert!(wide(780) > wide(500));
}

#[test]
fn a_letter_that_no_font_has_is_nothing() {
    assert_eq!(face(Font::Rounded, 780).glyph('\u{378}'), None);
    assert_eq!(face(Font::Poster, 400).glyph('\u{e0080}'), None);
}

#[test]
fn pairs_of_letters_move_together() {
    let face = face(Font::Rounded, 780);
    let g = |c| face.glyph(c).unwrap();
    assert!(kern(&g('T'), &g('o')) < -0.02);
    assert_eq!(kern(&g('H'), &g('H')), 0.0);
}

#[test]
fn the_baseline_lies_below_the_middle_of_the_line() {
    for font in FONTS {
        let drop = face(font, 700).drop;
        assert!((0.25..0.42).contains(&drop), "{font:?} {drop}");
    }
}

#[test]
fn emoji_have_layers_of_colour() {
    if file(EMOJI).is_none() {
        return;
    }
    let id = file(EMOJI).unwrap().glyph_id('\u{1f600}');
    let all = colr::layers(id.0);
    assert!(all.len() > 3 && all.iter().any(|l| l.tone[3] == 255));
    assert!(colr::layers(0xFFFF).is_empty());
}

#[test]
fn letters_put_together_are_known_by_what_they_are_made_of() {
    let g = face(Font::Rounded, 780).glyph('o').unwrap();
    let one = g.parts()[0];
    let two = [one, one.right(1.0)];
    let made = made::joined(&two, 2.0);
    assert!((made.ink[2] - g.ink[2] - 1.0).abs() < 1e-4 && made.ink[1] == g.ink[1]);
    assert_eq!(made, made::joined(&two, 2.0));
    assert_ne!(made.id, made::joined(&two[..1], 2.0).id);
    assert_eq!(*made.parts(), two);
}
