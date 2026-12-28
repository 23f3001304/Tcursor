use super::{Ask, Kind, What, MOST_PIXELS};

fn ask(say: &str) -> Ask {
    Ask {
        say: say.into(),
        ..Ask::default()
    }
}

#[test]
fn a_request_is_put_in_order_or_turned_down_in_plain_words() {
    let a = ask("  a red \n fox  ").checked().unwrap();
    assert_eq!((a.say.as_str(), a.size), ("a red fox", [1024, 1024]));
    assert!(ask(" \n")
        .checked()
        .unwrap_err()
        .contains("what it should show"));
    assert!(ask(&"a".repeat(601)).checked().unwrap_err().contains("600"));
    let mut many = ask("a fox");
    many.like = vec!["a".into(); 4];
    assert!(many.checked().unwrap_err().contains("3 assets"));
    assert!(ask("a naked man").checked().is_err());
}

#[test]
fn every_size_is_one_the_models_can_paint() {
    for size in [
        [1920, 1080],
        [10, 10],
        [9000, 300],
        [4000, 4000],
        [777, 555],
    ] {
        let [w, h] = Ask {
            size,
            ..ask("a fox")
        }
        .checked()
        .unwrap()
        .size;
        assert_eq!((w % 16, h % 16), (0, 0), "{size:?}");
        assert!(w >= 256 && h >= 256 && w * h <= MOST_PIXELS, "{w} x {h}");
    }
    let wide = Ask {
        size: [1920, 1080],
        ..ask("a fox")
    }
    .checked()
    .unwrap()
    .size;
    assert_eq!(wide, [1920, 1072]);
    let scene = Ask {
        kind: Kind::Scene,
        ..ask("a hill")
    };
    assert_eq!(scene.clone().checked().unwrap().size, [1536, 864]);
    let solid = Ask {
        what: What::Model,
        ..scene
    };
    assert_eq!(solid.checked().unwrap().size, [1024, 1024]);
}

#[test]
fn the_name_is_the_first_words() {
    let name = ask("a small red fox with a blue scarf, sitting on a box").name();
    assert_eq!(name, "A small red fox with a blue scarf");
    assert_eq!(ask(&"x".repeat(90)).name().len(), 60);
}

#[test]
fn a_request_reads_the_way_the_ai_and_the_window_write_it() {
    let a: Ask = serde_json::from_str(
        r#"{"what": "picture", "say": "a mug", "kind": "object", "like": ["mug-1"], "seed": 7}"#,
    )
    .unwrap();
    assert_eq!((a.kind, a.seed, a.like.len()), (Kind::Object, Some(7), 1));
}
