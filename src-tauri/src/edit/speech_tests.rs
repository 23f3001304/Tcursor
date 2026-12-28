use super::*;

fn word(start_ms: u32, text: &str) -> CaptionWord {
    CaptionWord {
        start_ms,
        end_ms: start_ms + 150,
        text: text.into(),
    }
}

#[test]
fn a_request_is_made_tidy_or_turned_down() {
    let of = Say {
        say: "  Two \n words ".into(),
        pace: 9.0,
        ..Say::default()
    };
    let own = of.checked().unwrap();
    assert_eq!((own.say.as_str(), own.pace), ("Two words", PACE.1));
    assert!(Say::default().checked().is_err());
    let long = Say {
        say: "a".repeat(MOST_LETTERS + 1),
        ..Say::default()
    };
    assert!(long.checked().is_err());
}

#[test]
fn what_is_as_usual_is_not_written() {
    let of: Say = serde_json::from_str("{\"say\": \"Hello.\"}").unwrap();
    assert_eq!(serde_json::to_string(&of).unwrap(), "{\"say\":\"Hello.\"}");
}

#[test]
fn only_the_words_that_are_heard_count() {
    let own = Speech {
        ms: 900,
        part: Some([200, 600]),
        words: vec![
            word(0, "one"),
            word(250, "two"),
            word(500, "three"),
            word(700, "four"),
        ],
        ..Speech::default()
    };
    let said: Vec<(u32, u32, String)> =
        own.said().map(|w| (w.start_ms, w.end_ms, w.text)).collect();
    assert_eq!(said, [(50, 200, "two".into()), (300, 400, "three".into())]);
    assert_eq!(own.long_ms(), 400);
}

#[test]
fn a_file_is_one_plain_name() {
    assert!(plain_file("voice_0a1b.wav"));
    for bad in ["../voice.wav", "a/b.wav", "voice.mp3", ".wav", ""] {
        assert!(!plain_file(bad), "{bad}");
    }
}
