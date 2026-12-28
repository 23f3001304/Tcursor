use super::*;

fn effect(kind: EffectKind, object: Option<&str>) -> EffectRegion {
    EffectRegion {
        id: "e1".into(),
        kind,
        start_ms: 1000,
        end_ms: 4000,
        fade_in_ms: 250,
        fade_out_ms: 500,
        mode: None,
        dim: Some(0.7),
        radius: None,
        feather: None,
        layer: 2,
        rect: None,
        strength: None,
        roundness: None,
        object: object.map(Into::into),
    }
}

#[test]
fn a_spotlight_for_an_object_darkens_everything_but_it() {
    let all = [
        effect(EffectKind::Spotlight, None),
        effect(EffectKind::Spotlight, Some("o1")),
        effect(EffectKind::Blur, None),
    ];
    let fx = ClickFxSettings::default();
    let (rest, looks) = split(&all, &fx);
    assert_eq!(rest, [all[0].clone(), all[2].clone()]);
    let [look] = &looks[..] else {
        panic!("{looks:?}");
    };
    let only = look.only.as_ref().unwrap();
    assert!(only.rest && only.object == "o1");
    assert_eq!((look.start_ms, look.end_ms, look.layer), (1000, 4000, 2));
    let off = ClickFxSettings {
        enabled: false,
        ..fx
    };
    assert!(split(&all, &off).1.is_empty());
}
