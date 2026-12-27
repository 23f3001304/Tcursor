# src-tauri/src/export/looks/ink/letters/shape/signs.rs

What kind of sign a character is.

## shaped

```rust
pub fn shaped(c: char) -> bool
```

Letters that change their form, their order or their height next to others.

## strung

```rust
pub fn strung(c: char) -> bool
```

Scripts whose letters hang together. No space goes between them.

## from_right

```rust
pub fn from_right(c: char) -> bool
```

Letters that are read from the right.

## reads_back

```rust
pub fn reads_back(words: &str) -> bool
```

Whether a text is read from the right. Its first letter says it.

## hidden

```rust
pub fn hidden(c: char) -> bool
```

Signs that cannot be seen: joiners, direction marks, control characters.

## joins

```rust
pub fn joins(c: char) -> bool
```

Signs that belong to the letter before them.

## leads

```rust
pub fn leads(c: char) -> bool
```

Vowel signs that are written after their letter but stand before it.

## binds

```rust
pub fn binds(c: char) -> bool
```

Signs that tie the next letter to this one.

## alone

```rust
pub fn alone(c: char) -> bool
```

Chinese and Japanese letters: a line may break before and after each of them.

## closes

```rust
pub fn closes(c: char) -> bool
```

Signs that may not start a line.

## turned

```rust
pub fn turned(c: char) -> char
```

Brackets look the other way in a text that runs to the left.

## clusters

```rust
pub fn clusters(s: &str) -> Vec<&str>
```

A text in the pieces that a reader sees as one letter each.
