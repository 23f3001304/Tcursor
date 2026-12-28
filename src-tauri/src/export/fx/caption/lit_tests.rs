use super::*;

fn on(pill: Option<([u8; 3], u8)>) -> CaptionStyle {
    let (pill_color, pill_alpha) = pill.unwrap_or(([0; 3], 0));
    CaptionStyle {
        pill: pill.is_some(),
        pill_color,
        pill_alpha,
        ..CaptionStyle::default()
    }
}

// The same table stands in `captionLit.test.ts`: the preview and the export show the same colour.
#[test]
fn the_spoken_word_can_be_read_on_its_box() {
    for (accent, box_color, alpha, wants) in [
        ([59, 107, 255], [0, 0, 0], 80, [118, 151, 255]),
        ([239, 68, 68], [0, 0, 0], 80, [243, 115, 115]),
        ([250, 204, 21], [0, 0, 0], 80, [250, 204, 21]),
        ([250, 204, 21], [255, 255, 255], 100, [138, 112, 12]),
        ([59, 107, 255], [0, 0, 0], 62, [157, 181, 255]),
    ] {
        let got = lit(&on(Some((box_color, alpha))), accent);
        assert_eq!(got, wants, "{accent:?} on {box_color:?}");
    }
}

#[test]
fn a_colour_that_was_picked_stays() {
    let own = CaptionStyle {
        highlight_color: Some([10, 10, 10]),
        ..on(Some(([0; 3], 62)))
    };
    assert_eq!(lit(&own, [59, 107, 255]), [10, 10, 10]);
    assert_eq!(lit(&on(None), [59, 107, 255]), [59, 107, 255]);
}
