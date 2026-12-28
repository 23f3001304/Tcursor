use super::*;

#[test]
fn a_text_is_cut_into_sentences() {
    let all = sentences(
        "Dr. Lee pays $3.50 for tea, e.g. green. \"Really?\" she asks. Yes... It is 9 p.m. now! ok",
    );
    assert_eq!(
        all,
        [
            "Dr. Lee pays $3.50 for tea, e.g. green.",
            "\"Really?\" she asks.",
            "Yes...",
            "It is 9 p.m. now! ok",
        ]
    );
    assert_eq!(sentences("One line"), ["One line"]);
    assert!(sentences("  ").is_empty());
}

#[test]
fn words_know_the_letter_they_begin_with() {
    let all = tokens("Tr\u{e4}ge \u{2013} but \"fast\".");
    let all: Vec<(usize, &str)> = all.iter().map(|t| (t.at, t.text)).collect();
    // The dash stays with the word before it.
    assert_eq!(
        all,
        [(0, "Tr\u{e4}ge \u{2013}"), (8, "but"), (12, "\"fast\".")]
    );
}

#[test]
fn a_long_word_and_a_number_take_longer() {
    assert!(weight("camera") > weight("cat"));
    assert!(weight("128%") > weight("one"));
    assert!(weight("a") >= 0.6);
}

#[test]
fn signs_do_not_make_a_word_another_one() {
    assert_eq!(bare("\"Don't!\""), "dont");
    assert!(pauses("closer,") && pauses("(there).") && !pauses("don't"));
}
