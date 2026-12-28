# src-tauri/src/ai/director/library/find.rs

Finds the entries that fit a question. No model and no list of synonyms: each entry carries the words somebody may use who does not know its name.

## EMPTY

Words that stand in every question and say nothing about what is looked for.

## WORTH

What a hit counts in the name, in the words to search for, in what it is for, and in its family.

## SAME

Two words are the same when so much of the shorter one is the same, from the first letter on.

## LEAST

The fewest letters that must be the same for that.

## Told

An entry with the bare words of its four fields.

## words

```rust
fn words(text: &str) -> Vec<String>
```

The words of a text in small letters, without their endings.

## stem

```rust
fn stem(w: &str) -> String
```

A word without "ing", "ed", "es" or "s", and with "y" for "ies". Three letters always stay.

## alike

```rust
fn alike(a: &str, b: &str) -> bool
```

Whether two bare words mean the same: "rank" and "ranking", but not "part" and "party".

## told

Every entry with its words, taken apart once.

## worth

```rust
fn worth(t: &Told, word: &str) -> f32
```

How well one word fits an entry: the best place in which it stands.

## find

```rust
pub fn find(question: &str, sort: Option<Sort>, most: usize) -> Vec<&'static Entry>
```

The best `most` entries, the best first, of one kind or of all. A word that few entries have counts for more. A question of empty words finds nothing.
