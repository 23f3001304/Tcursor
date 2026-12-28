# src-tauri/src/sound/music/theory/voicing.rs

Leads the voices of a chord into the next one.

## Choir

```rust
pub struct Choir {
    pub voices: usize,
    pub low: i32,
    pub high: i32,
}
```

How many voices there are and between which notes they stay.

## CLOSE

```rust
const CLOSE: [(i32, i32); 3] = [(3, 53), (4, 48), (7, 41)];
```

How near two notes may lie down low.

## muddy

```rust
fn muddy(v: &[i32]) -> i32
```

What a chord costs that is too thick at the bottom or has gaps.

## way

```rust
fn way(from: &[i32], to: &[i32]) -> i32
```

What the way from one chord to the next costs. The top voice counts most, and outer voices that move in fifths or octaves cost extra.

## Choir::middle

```rust
fn middle(&self) -> i32
```

The middle of the range.

## Choir::all

```rust
fn all(&self, notes: &[i32], root: i32) -> Vec<Vec<i32>>
```

Every way to spread the notes.

## Choir::sing

```rust
pub fn sing(&self, chord: &Chord, root: i32, now: Option<&[i32]>) -> Vec<i32>
```

The best one after the chord that sounds now.

## Choir::through

```rust
pub fn through(&self, chords: &[Chord], root: i32) -> Vec<Vec<i32>>
```

A whole row of chords.
