# src-tauri/src/sound/music/theory/chord.rs

Chords, written as steps of the scale: "1maj7", "b6", "4/5".

## Chord

```rust
pub struct Chord {
    pub root: i32,
    pub over: Vec<i32>,
    pub bass: i32,
}
```

Its root, what lies over it, and its bass.

## KINDS

```rust
const KINDS: [(&str, &[i32]); 19] = ..;
```

The kinds of chords and the half tones they stand for.

## step

```rust
fn step(text: &str) -> Option<(i32, &str)>
```

Reads the step at the start of a text.

## Chord::read

```rust
pub fn read(text: &str) -> Option<Self>
```

Reads one chord.

## Chord::telling

```rust
pub fn telling(&self) -> Vec<i32>
```

Its notes, the ones that make it what it is first.

## Chord::has

```rust
pub fn has(&self, note: i32) -> bool
```

Whether a note belongs to it.

## row

```rust
pub fn row(text: &str) -> Vec<Chord>
```

Reads several chords in a row.
