use super::super::tests::{no, put};
use super::now;
use crate::ai::director::fixture::workspace;
use crate::settings::background::BackgroundKind;
use crate::settings::cursor::CursorStyle;
use crate::settings::model::ClickFxStyle;
use serde_json::json;

#[test]
fn the_look_of_the_video_is_set_in_one_go() {
    let (mut w, _) = workspace();
    let keys = w.draft.settings.hotkeys.clone();
    let v = json!({"do": "style",
        "ground": {"tone": "#f2d3a4", "dark": 0.1},
        "window": {"room": 0.08, "corner": 0.03},
        "pointer": {"size": 2},
        "clicks": {"kind": "ripple", "tone": "#1C7BAB"},
        "colours": {"kind": "golden"}});
    put(&mut w, v).unwrap();
    let s = &w.draft.settings;
    assert_eq!(
        (s.background.kind, s.background.solid),
        (BackgroundKind::Solid, [242, 211, 164])
    );
    assert_eq!(
        (
            s.appearance.presenter.pad,
            s.appearance.screen.screen_radius
        ),
        (0.08, 0.03)
    );
    assert_eq!(
        (s.cursor.style, s.cursor.size),
        (CursorStyle::Enhanced, 2.0)
    );
    assert_eq!(
        (s.clickfx.style, s.clickfx.color),
        (ClickFxStyle::Ripple, [28, 123, 171])
    );
    assert_eq!(s.hotkeys, keys);
    let said = now(&w.draft, false);
    for part in [
        "ground tone #f2d3a4",
        "clicks ripple #1c7bab",
        "colours golden",
    ] {
        assert!(said.contains(part), "{said}");
    }
}

#[test]
fn the_window_and_the_webcam_have_a_brightness_of_their_own() {
    let (mut w, _) = workspace();
    let was = w.draft.settings.appearance.clone();
    put(&mut w, json!({"do": "style", "window": {"light": 0.6}})).unwrap();
    let s = &w.draft.settings;
    assert_eq!((s.light.window, s.light.camera), (0.6, 1.0));
    assert_eq!(s.appearance, was);
    assert!(now(&w.draft, false).contains("light 0.6"));
}

#[test]
fn a_gradient_without_a_middle_loses_the_old_one() {
    let (mut w, _) = workspace();
    let three =
        json!({"do": "style", "ground": {"from": "#000000", "mid": "#ff0000", "to": "#ffffff"}});
    put(&mut w, three).unwrap();
    assert_eq!(w.draft.settings.background.gradient_mid, Some([255, 0, 0]));
    put(
        &mut w,
        json!({"do": "style", "ground": {"from": "#000000", "to": "#ffffff"}}),
    )
    .unwrap();
    assert_eq!(w.draft.settings.background.gradient_mid, None);
}

#[test]
fn a_wrong_look_is_refused_with_the_reason() {
    let (mut w, _) = workspace();
    let style = |part: &str, v: serde_json::Value| json!({"do": "style", part: v});
    no(&mut w, json!({"do": "style"}), "at least one part");
    no(&mut w, style("ground", json!({"tone": "sand"})), "#rrggbb");
    no(
        &mut w,
        style("ground", json!({"tone": "#ffffff", "paper": "sand"})),
        "one of",
    );
    no(
        &mut w,
        style("ground", json!({"from": "#ffffff"})),
        "needs \"from\" and \"to\"",
    );
    no(
        &mut w,
        style("ground", json!({"paper": "folds-ocean"})),
        "folds-ocean-folds",
    );
    no(
        &mut w,
        style("window", json!({"rom": 0.1})),
        "It has room, corner",
    );
    no(
        &mut w,
        style("pointer", json!({"size": 9})),
        "from 0.4 to 3",
    );
    no(
        &mut w,
        style("webcam", json!({"shape": "circle"})),
        "no webcam",
    );
    no(
        &mut w,
        style("clicks", json!({"kind": "boom"})),
        "one of none, ripple",
    );
}

#[test]
fn clicks_and_pointer_can_be_switched_off() {
    let (mut w, _) = workspace();
    put(
        &mut w,
        json!({"do": "style", "clicks": {"kind": "none"}, "pointer": {"show": false}}),
    )
    .unwrap();
    let s = &w.draft.settings;
    assert_eq!(
        (s.clickfx.style, s.cursor.style),
        (ClickFxStyle::None, CursorStyle::Hidden)
    );
    let said = now(&w.draft, false);
    assert!(said.contains("pointer hidden; clicks none"), "{said}");
}
