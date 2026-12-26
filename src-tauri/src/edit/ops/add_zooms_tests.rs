use crate::edit::model::{EditDoc, Zoom};
use crate::edit::ops::api::{apply, EditOp};

fn zoom(id: &str, start_ms: u32, end_ms: u32) -> Zoom {
    serde_json::from_str(&format!(
        r#"{{"id":"{id}","start_ms":{start_ms},"end_ms":{end_ms},"target":"cursor","scale":1.7,
            "easing":"linear","easing_out":"ease_in","zoom_in_ms":111,"zoom_out_ms":222}}"#
    ))
    .unwrap()
}

fn doc(zooms: Vec<Zoom>) -> EditDoc {
    EditDoc {
        clip_ms: 10_000,
        zooms,
        ..Default::default()
    }
}

#[test]
fn added_zooms_keep_every_value_and_take_fresh_ids() {
    let mut d = doc(vec![zoom("z4", 0, 1000)]);
    apply(
        &mut d,
        EditOp::AddZooms {
            zooms: vec![zoom("z4", 2000, 3000), zoom("", 4000, 5000)],
        },
    );
    assert_eq!(
        d.zooms[1..],
        [zoom("z5", 2000, 3000), zoom("z6", 4000, 5000)]
    );
}

#[test]
fn an_added_zoom_never_overlaps_one_that_is_there_or_one_just_added() {
    let mut d = doc(vec![zoom("z0", 1000, 2000)]);
    apply(
        &mut d,
        EditOp::AddZooms {
            zooms: vec![
                zoom("", 1500, 2500),
                zoom("", 2000, 3000),
                zoom("", 2900, 4000),
            ],
        },
    );
    assert_eq!(
        d.zooms,
        vec![zoom("z0", 1000, 2000), zoom("z1", 2000, 3000)]
    );
}

#[test]
fn added_zooms_are_clamped_to_the_clip_and_an_unknown_curve_is_made_smooth() {
    let mut d = doc(vec![]);
    let odd = Zoom {
        easing: "wobble".into(),
        easing_out: Some("smooth".into()),
        ..zoom("", 9000, 12_000)
    };
    apply(
        &mut d,
        EditOp::AddZooms {
            zooms: vec![odd, zoom("", 11_000, 12_000)],
        },
    );
    assert_eq!(d.zooms.len(), 1);
    let z = &d.zooms[0];
    assert_eq!((z.start_ms, z.end_ms), (9000, 10_000));
    assert_eq!(
        (z.easing.as_str(), z.easing_out.as_deref()),
        ("smooth", None)
    );
}
