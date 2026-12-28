use super::*;

// INVARIANT: runs on every Windows with a voice, and one without a voice has nothing to test.
#[test]
fn windows_says_when_each_word_begins() {
    let Some(v) = Win32Voice.voices().into_iter().next() else {
        return;
    };
    let text = "One \u{1F600} two, three.";
    let said = Win32Voice.say(text, &v.name, 1.0).unwrap();
    assert!(said.wav.starts_with(b"RIFF") && said.wav.len() > 8_000);
    let at = |word: &str| {
        let letter = text.split(word).next().unwrap().chars().count();
        let own = said.marks.iter().find(|m| m.0 == letter);
        own.unwrap_or_else(|| panic!("{word}: {:?}", said.marks)).1
    };
    assert!(at("One") < at("two") && at("two") < at("three"));
    let quick = Win32Voice.say(text, &v.name, 1.5).unwrap();
    assert!(quick.wav.len() < said.wav.len() * 9 / 10);
}

#[test]
fn letters_beyond_16_bits_count_once() {
    assert_eq!(letters("a\u{1F600}b", 0), 0);
    assert_eq!(letters("a\u{1F600}b", 1), 1);
    assert_eq!(letters("a\u{1F600}b", 3), 2);
}
