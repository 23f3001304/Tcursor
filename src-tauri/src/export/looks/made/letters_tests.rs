use super::*;

fn word(text: &str) -> Made {
    Made {
        word: Some(Word {
            text: text.into(),
            ..Word::default()
        }),
        ..Made::default()
    }
}

#[test]
fn a_word_lies_in_the_middle_and_fits_every_picture() {
    for (text, out) in [
        ("Invite", [1920.0, 1080.0]),
        ("A much longer word", [1080.0, 1920.0]),
        ("O", [1080.0, 1080.0]),
    ] {
        let l = laid(&word(text), out).unwrap();
        let on = l.boxes.iter().copied().reduce(both).unwrap();
        let wide = out[0] / out[1];
        assert!((on[0] + on[2]).abs() < 1e-3 && (on[1] + on[3]).abs() < 1e-3);
        assert!(on[2] - on[0] <= wide * 0.901 && on[3] - on[1] <= 0.801);
        assert_eq!(l.boxes.len(), text.replace(' ', "").len());
        assert!(l.fields[0] * l.fields[1] >= l.boxes.len());
    }
}

#[test]
fn the_hole_is_that_of_the_roundest_letter() {
    let hole = |t: &str| {
        let l = laid(&word(t), [1920.0, 1080.0]).unwrap();
        let nth = l.boxes.iter().position(|b| {
            let [x, y, ..] = l.hole;
            b[0] < x && x < b[2] && b[1] < y && y < b[3]
        });
        (nth.unwrap(), l.full)
    };
    assert_eq!(hole("Go"), (1, false));
    assert_eq!(hole("Till"), (1, true));
    assert!(hole("Let").0 > 0);
    assert!(hole("TILL").1, "the widest place of the ink");
}

#[test]
fn a_word_without_letters_draws_nothing() {
    let l = laid(&word("  "), [1920.0, 1080.0]).unwrap();
    let page = Page::of([1920.0, 1080.0], Default::default());
    assert!(l.boxes.is_empty() && l.sheet(page).quads.is_empty());
}
