use super::*;
use serde_json::json;

#[test]
fn colours_have_names_shades_and_ways_between_them() {
    let mut art = Art::default();
    art.tones.insert("sea".into(), "#0000ff".into());
    assert_eq!(art.tone("sea/0.5"), Some(([0.0, 0.0, 1.0], 0.5)));
    assert_eq!(art.tone("#fff"), Some(([1.0; 3], 1.0)));
    assert_eq!(art.tone("#000000>sea/0.5"), Some(([0.0, 0.0, 0.5], 1.0)));
    assert!(art.tone("accent").is_some() && art.tone("no such").is_none());
}

#[test]
fn a_row_can_be_written_in_three_ways() {
    let rows: Vec<Row> =
        serde_json::from_value(json!([7, ["May", 12, 14.5], {"name": "June", "value": 3}]))
            .unwrap();
    assert_eq!(
        (rows[0].value, rows[1].name.as_str(), rows[1].at(1)),
        (7.0, "May", 14.5)
    );
    assert_eq!((rows[2].name.as_str(), rows[2].at(4)), ("June", 0.0));
}

#[test]
fn every_style_has_all_colours() {
    let first = ready::styles::styles()[0].tones.keys().collect::<Vec<_>>();
    for s in ready::styles::styles() {
        assert_eq!(s.tones.keys().collect::<Vec<_>>(), first, "{}", s.key);
        let art = Art {
            style: s.key.clone(),
            ..Art::default()
        };
        assert!(first.iter().all(|t| art.tone(t).is_some()), "{}", s.key);
    }
}

#[test]
fn icons_are_found_by_what_they_show() {
    use ready::icons::{find, icon};
    assert_eq!(find("rocket", 3)[0], "rocket");
    assert!(find("arrow up", 5)
        .iter()
        .all(|n| n.contains("arrow") && n.contains("up")));
    assert!(icon("heart-filled").is_some() && icon("nothing-like-it").is_none());
}

#[test]
fn the_pictures_of_rows_are_known_like_those_of_parts() {
    let art = |asset: &str| {
        let rows = json!([{"name": "One", "asset": asset}, {"name": "Two", "asset": "@12.5"}]);
        let part = json!([{"kind": "picture", "asset": "row", "many": {"data": "cards"}}]);
        patched(
            &Art::default(),
            &json!({"data": {"cards": rows}, "parts": part}),
        )
    };
    let own = art("a1").unwrap();
    assert_eq!((own.assets(), own.moments()), (vec!["a1"], vec![12_500]));
    assert!(
        art("@photo-harbour").unwrap().assets().is_empty(),
        "it needs no copy in a project"
    );
    assert!(art("@photo-nowhere")
        .unwrap_err()
        .contains("@photo-harbour"));
}

#[test]
fn objects_are_cut_out_in_rows_and_in_graphics_inside_too() {
    let row = json!([{"name": "One", "asset": "@cam"}, {"name": "Two", "asset": "a1"}]);
    let inside = json!({"data": {"cards": row}, "parts": [
        {"kind": "picture", "asset": "row", "only": "o3", "many": {"data": "cards"}}]});
    let mut own = patched(
        &Art::default(),
        &json!({"parts": [
            {"kind": "picture", "asset": "@screen", "only": "o1"},
            {"kind": "picture", "asset": "@screen"},
            {"kind": "graphic", "art": inside}]}),
    )
    .unwrap();
    let cut = |film, id: &str| (film, id.to_string());
    assert_eq!(
        own.cut_outs(),
        [cut(Film::Screen, "o1"), cut(Film::Cam, "o3")]
    );
    assert_eq!((own.films().len(), own.assets()), (2, vec!["a1"]));
    own.forget("o3");
    assert_eq!(own.cut_outs(), [cut(Film::Screen, "o1")]);
}
