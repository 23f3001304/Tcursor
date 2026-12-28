use super::*;

fn all() -> Vec<Voice> {
    system::System::new().voices().unwrap()
}

fn of(voice: &str, language: &str) -> Say {
    Say {
        say: "Hello.".into(),
        voice: voice.into(),
        language: language.into(),
        ..Say::default()
    }
}

#[test]
fn a_voice_is_found_by_name_by_habit_and_by_language() {
    let all = all();
    let name = |v: &str, l: &str, usual: &str| voice(&all, &of(v, l), usual).map(|v| v.name);
    assert_eq!(name("otto", "", "Ada").unwrap(), "Otto");
    assert_eq!(name("", "", "Otto").unwrap(), "Otto");
    assert_eq!(name("", "de", "Ada").unwrap(), "Otto");
    assert_eq!(name("", "en-GB", "").unwrap(), "Ada");
}

#[test]
fn a_voice_that_is_not_there_is_never_another_one() {
    let all = all();
    let e = voice(&all, &of("Hugh", ""), "Ada").unwrap_err();
    assert!(e.contains("Hugh") && e.contains("Ada, Otto"), "{e}");
    let e = voice(&all, &of("", "fr"), "Ada").unwrap_err();
    assert!(e.contains("\"fr\""), "{e}");
    assert!(voice(&[], &of("", ""), "")
        .unwrap_err()
        .contains("settings"));
}
