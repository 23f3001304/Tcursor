use super::{find, is_installed, model_path, resolve_model, MODELS};
use crate::settings::captions::CaptionStyle;

#[test]
fn the_table_carries_the_four_models_and_the_file_of_each_comes_first() {
    let bytes = |id: &str| find(id).unwrap().pack.files[0].bytes;
    assert_eq!(bytes("base.en"), 147_964_211);
    assert_eq!(bytes("small.en"), 487_614_201);
    assert_eq!(bytes("tiny.en"), 77_704_715);
    assert!(find("base").unwrap().multilingual);
    assert!(!find("base.en").unwrap().multilingual);
    assert!(find("nonsense").is_none());
    for m in &MODELS {
        let first = m.pack.files[0].to;
        assert_eq!(first, format!("whisper/ggml-{}.bin", m.id));
    }
}

// INVARIANT: versions before the shared folder kept them here, and nobody should have to fetch them again.
#[test]
fn models_lie_where_they_always_did() {
    let old = crate::settings::store::own_folder().join("models");
    assert_eq!(crate::packs::folder(), old);
    assert_eq!(model_path("base.en"), old.join("whisper/ggml-base.en.bin"));
}

#[test]
fn auto_language_needs_a_multilingual_model_and_says_so() {
    let en_only = CaptionStyle {
        language: "auto".into(),
        model: "base.en".into(),
        ..Default::default()
    };
    let err = resolve_model(&en_only).unwrap_err();
    let multilingual = find("base").unwrap().label;
    assert!(
        err.contains(multilingual),
        "the message must name the model to switch to: {err}"
    );
    let multi = CaptionStyle {
        language: "auto".into(),
        model: "base".into(),
        ..Default::default()
    };
    assert_eq!(resolve_model(&multi).unwrap().id, "base");
    let plain = CaptionStyle::default();
    assert_eq!(resolve_model(&plain).unwrap().id, "base.en");
}

#[test]
fn an_unknown_model_id_is_an_error_not_a_silent_default() {
    let s = CaptionStyle {
        model: "medium.en".into(),
        ..Default::default()
    };
    assert!(resolve_model(&s).is_err());
}

#[test]
fn installed_means_a_known_id_whose_file_is_really_on_disk() {
    assert!(
        !is_installed("nonsense"),
        "an unknown id can never be installed"
    );
    if !model_path("base.en").exists() {
        eprintln!("SKIP installed_means_a_known_id_whose_file_is_really_on_disk: ggml-base.en.bin not installed (run the Captions panel's download once)");
        return;
    }
    assert!(is_installed("base.en"));
}
