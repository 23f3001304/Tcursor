# src-tauri/src/make/voice/text.rs

A text as somebody who speaks sees it.

## SHORT

```rust
const SHORT: [&str; 20] = [
    "mr", "mrs", "ms", "dr", "prof", "st", "vs", "e.g", "i.e", "no", "nr", "approx", "ca", "bzw",
    "z.b", "d.h", "usw", "p.ej", "sr", "fig",
];
```

What ends with a dot without ending a sentence.

## CLOSES

```rust
const CLOSES: &[char];
```

What may stand behind the dot of a sentence.

## ENDS

```rust
const ENDS: &[char] = &['.', '!', '?', '\u{2026}'];
```

What ends a sentence.

## BREAKS

```rust
const BREAKS: &[char] = &[
    ',', ';', ':', '.', '!', '?', '\u{2026}', '\u{2013}', '\u{2014}',
];
```

What a voice pauses at.

## ends

```rust
fn ends(word: &str, next: &str) -> bool
```

Whether a sentence ends with this word.

## sentences

```rust
pub fn sentences(text: &str) -> Vec<String>
```

The sentences of a text. Each is said by itself.

## Token

```rust
pub struct Token<'a> {
    pub at: usize,
    pub text: &'a str,
}
```

A word and the letter it begins with.

## tokens

```rust
pub fn tokens(sentence: &str) -> Vec<Token<'_>>
```

The words of a sentence. A dash that stands alone belongs to the word before it.

## pauses

```rust
pub fn pauses(word: &str) -> bool
```

Whether a voice pauses after this word.

## bare

```rust
pub fn bare(word: &str) -> String
```

Lower case letters and numbers only, for telling whether two words are the same.

## weight

```rust
pub fn weight(word: &str) -> f32
```

About how long a word takes to say, in syllables.
