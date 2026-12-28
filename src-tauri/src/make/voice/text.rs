// What ends with a dot without being the end of a sentence.
const SHORT: [&str; 20] = [
    "mr", "mrs", "ms", "dr", "prof", "st", "vs", "e.g", "i.e", "no", "nr", "approx", "ca", "bzw",
    "z.b", "d.h", "usw", "p.ej", "sr", "fig",
];
const CLOSES: &[char] = &['"', '\'', ')', ']', '\u{201d}', '\u{2019}', '\u{bb}'];
const ENDS: &[char] = &['.', '!', '?', '\u{2026}'];
const BREAKS: &[char] = &[
    ',', ';', ':', '.', '!', '?', '\u{2026}', '\u{2013}', '\u{2014}',
];

fn ends(word: &str, next: &str) -> bool {
    let bare = word.trim_end_matches(CLOSES);
    if !bare.ends_with(ENDS) {
        return false;
    }
    let own = bare.trim_end_matches(ENDS).to_lowercase();
    let own = own.trim_start_matches(|c: char| !c.is_alphanumeric());
    let short = bare.ends_with('.') && (SHORT.contains(&own) || own.chars().count() == 1);
    !short
        && !next
            .chars()
            .find(|c| c.is_alphabetic())
            .is_some_and(char::is_lowercase)
}

// The sentences of a text. Each is said by itself, so that one can be said again alone.
pub fn sentences(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<String> = Vec::new();
    let mut now: Vec<&str> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        now.push(w);
        if words.get(i + 1).is_none_or(|next| ends(w, next)) {
            out.push(std::mem::take(&mut now).join(" "));
        }
    }
    out
}

// A word of a sentence and the letter it begins with, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Token<'a> {
    pub at: usize,
    pub text: &'a str,
}

// The words of a sentence. A dash that stands alone belongs to the word before it.
pub fn tokens(sentence: &str) -> Vec<Token<'_>> {
    let mut out: Vec<Token> = Vec::new();
    let (mut from, mut at) = (0, 0);
    for piece in sentence.split_inclusive(char::is_whitespace) {
        let text = piece.trim();
        if text.chars().any(char::is_alphanumeric) {
            out.push(Token { at, text });
        } else if let Some(last) = out.last_mut().filter(|_| !text.is_empty()) {
            let begin = last.text.as_ptr() as usize - sentence.as_ptr() as usize;
            last.text = &sentence[begin..from + text.len()];
        }
        from += piece.len();
        at += piece.chars().count();
    }
    out
}

pub fn pauses(word: &str) -> bool {
    word.trim_end_matches(CLOSES).ends_with(BREAKS)
}

// Lower case letters and numbers only, for telling whether two words are the same.
pub fn bare(word: &str) -> String {
    let own = word.chars().filter(|c| c.is_alphanumeric());
    own.flat_map(char::to_lowercase).collect()
}

// About how long a word takes to say, in syllables. A digit is a short word of its own.
pub fn weight(word: &str) -> f32 {
    let mut vowel = false;
    let mut sum: f32 = 0.0;
    for c in word.to_lowercase().chars() {
        let own =
            "aeiouy\u{e4}\u{f6}\u{fc}\u{e1}\u{e9}\u{ed}\u{f3}\u{fa}\u{e0}\u{e8}\u{ea}".contains(c);
        if own && !vowel {
            sum += 1.0;
        }
        vowel = own;
        sum += match c {
            c if c.is_ascii_digit() => 1.4,
            '%' => 2.0,
            c if c.is_alphabetic() => 0.14,
            _ => 0.0,
        };
    }
    sum.max(0.6)
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
