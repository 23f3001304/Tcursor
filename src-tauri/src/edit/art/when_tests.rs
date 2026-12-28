use super::*;
use crate::edit::art::num::Num;
use crate::edit::art::part::moves::Move;

fn read(text: &str) -> When {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_number_is_written_as_before() {
    let w = read("1.25");
    assert_eq!(w, When::from(1.25));
    assert_eq!(serde_json::to_string(&w).unwrap(), "1.25");
    let m: Move = serde_json::from_str("{\"how\": \"up\", \"at\": 0.5}").unwrap();
    assert_eq!(
        serde_json::to_string(&m).unwrap(),
        "{\"how\":\"up\",\"at\":0.5,\"secs\":0.5}"
    );
}

#[test]
fn words_can_say_which_time_and_how_much_later() {
    let cue = |say: &str, nth, off| Cue {
        say: say.into(),
        nth,
        off,
    };
    let of = |text: &str| read(&format!("\"{text}\"")).cue.unwrap();
    assert_eq!(of("push"), cue("push", 1, 0.0));
    assert_eq!(of("three clicks"), cue("three clicks", 1, 0.0));
    assert_eq!(of("push #2 -0.15"), cue("push", 2, -0.15));
    assert_eq!(of("push +0.2"), cue("push", 1, 0.2));
    assert_eq!(of("30 percent"), cue("30 percent", 1, 0.0));
}

#[test]
fn the_seconds_stay_behind_the_words() {
    let w = When {
        secs: 2.35,
        cue: Cue::read("push #2 +0.2"),
    };
    let text = serde_json::to_string(&w).unwrap();
    assert_eq!(text, "\"push #2 +0.2 = 2.35\"");
    assert_eq!(read(&text), w);
}

#[test]
fn what_is_no_word_is_turned_down() {
    for bad in ["\"\"", "\"#2\"", "\"...\"", "\"push = soon\""] {
        assert!(serde_json::from_str::<When>(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_led_value_can_wait_for_words_too() {
    let n: Num = serde_json::from_str("[[\"push\", 0], [1.5, 1, \"out\"], [-0.5, 0]]").unwrap();
    let Num::Keys(k) = &n else { panic!("{n:?}") };
    assert_eq!(k[0].at.cue.as_ref().unwrap().say, "push");
    assert_eq!((k[1].at.secs, k[2].at.secs), (1.5, -0.5));
    let text = serde_json::to_string(&n).unwrap();
    assert_eq!(text, "[[\"push = 0\",0.0],[1.5,1.0,\"out\"],[-0.5,0.0]]");
}
