use super::*;

fn shot(steps: Vec<Step>) -> Shot {
    Shot {
        at: "https://www.rowan.test/".into(),
        steps,
        ..Shot::default()
    }
}

fn read(text: &str) -> Shot {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_list_is_read_as_somebody_writes_it_and_written_back_the_same() {
    let text = r#"{"at":"rowan.test","show":"how a plan begins","steps":[{"do":"click","on":"Start a plan","sees":"A new plan"},{"do":"type","on":"Name","text":"Launch film"},{"do":"wait","secs":0.5},{"do":"drag","on":"the block","by":[0.2,0.0]}]}"#;
    let s = read(text);
    s.check().unwrap();
    assert_eq!(serde_json::to_string(&s).unwrap(), text);
}

#[test]
fn a_step_that_lacks_something_is_named() {
    for (step, says) in [
        (Step::new(Act::Click, "", ""), "Step 1"),
        (Step::new(Act::Type, "Name", ""), "the words"),
        (Step::new(Act::Press, "", "F12"), "one of these keys"),
        (Step::new(Act::Wait, "", ""), "secs"),
        (Step::new(Act::Drag, "the block", ""), "by"),
        (Step::new(Act::Moment, "", ""), "a name"),
        (Step::new(Act::Click, &"x".repeat(500), ""), "too long"),
    ] {
        let e = shot(vec![step]).check().unwrap_err();
        assert!(e.contains(says), "{e}");
    }
    assert!(shot(Vec::new()).check().is_err());
    assert!(serde_json::from_str::<Step>(r#"{"do":"click","onn":"x"}"#).is_err());
    assert!(serde_json::from_str::<Step>(r#"{"do":"run","text":"cmd"}"#).is_err());
}

#[test]
fn only_websites_are_addresses() {
    for bad in [
        "file:///C:/Users",
        "javascript:alert(1)",
        "chrome://settings",
        "https://me:secret@bank.test",
        "https://",
        "https://a b.test",
        "https://..test",
        "Blender",
        "C:\\film.html",
    ] {
        assert!(Site::of(bad).is_err(), "{bad}");
    }
    let s = Site::of(" HTTP://127.0.0.1:5000/a?b#c ").unwrap();
    assert_eq!(s.address, "http://127.0.0.1:5000/a?b#c");
    assert_eq!((s.host.as_str(), s.port), ("127.0.0.1", Some(5000)));
    assert!(s.holds("http://127.0.0.1:5000/b"));
    assert!(!s.holds("http://127.0.0.1:5001/b"), "another program");
    assert_eq!(
        Site::of("Rowan.test").unwrap().address,
        "https://Rowan.test"
    );
}

#[test]
fn a_demo_stays_on_its_site() {
    let site = Site::of("https://www.rowan.test").unwrap();
    for near in ["rowan.test", "www.rowan.test", "app.rowan.test"] {
        assert!(site.holds(near), "{near}");
    }
    for far in ["rowan.test.evil.test", "growan.test", "elsewhere.test", ""] {
        assert!(!site.holds(far), "{far}");
    }
    let away = shot(vec![Step::new(Act::Open, "", "https://elsewhere.test")]);
    assert!(away.check().unwrap_err().contains("leads away"));
    shot(vec![Step::new(Act::Open, "", "https://rowan.test/prices")])
        .check()
        .unwrap();
}

#[test]
fn a_window_is_not_a_website() {
    let mut s = shot(vec![Step::new(Act::Click, "File", "")]);
    s.at = "window:Untitled.blend - Blender".into();
    assert_eq!(s.window(), Some("Untitled.blend - Blender"));
    s.check().unwrap();
    s.at = "window: ".into();
    assert!(s.check().is_err());
    s.at = "window:Notes".into();
    s.steps = vec![Step::new(Act::Open, "", "https://rowan.test")];
    assert!(s.check().is_err());
}
