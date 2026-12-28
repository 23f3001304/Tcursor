# src-tauri/src/make/voice/numbers.rs

English numbers in words, for a voice that only knows words.

## small

```rust
fn small(n: u64) -> String
```

A number below 100.

## whole

```rust
fn whole(n: u64) -> String
```

A whole number.

## year

```rust
fn year(n: u64) -> String
```

A number that is a year, as in "nineteen eighty-four".

## digits

```rust
fn digits(text: &str) -> String
```

One digit after another.

## number

```rust
fn number(text: &str) -> Option<String>
```

A number as it is written: "38,000", "3.5", "2026" or "007". Nothing when it is none.

## nth

```rust
fn nth(own: &str) -> String
```

"third" of "three".

## many

```rust
fn many(own: &str) -> String
```

"nineties" of "ninety".

## row

```rust
fn row(text: &str) -> Option<String>
```

Several numbers in a row, as in "16:9".

## word

```rust
fn word(text: &str) -> String
```

One word. In a name such as "B2B" the number is said by itself.

## in_words

```rust
pub fn in_words(sentence: &str) -> String
```

A whole sentence.
