# src-tauri/src/sound/music/play/layers/mod.rs

What each player does with the chords.

## level

```rust
pub fn level(energy: f32) -> usize
```

Which of the three rhythms fits an energy.

## Player

```rust
struct Player<'a> {
    style: &'a Style,
    layer: &'a Layer,
    way: &'a Way,
    score: &'a Score,
    c: Chance,
    out: Vec<Event>,
    sung: Option<i32>,
}
```

One player and what it has played so far.

## Player::plays

```rust
fn plays(&self, i: usize) -> bool
```

Whether it plays in a bar.

## Player::note

```rust
fn note(&mut self, at: f32, note: i32, secs: f32, loud: f32, open: f32)
```

Adds a note, a little early or late like a hand.

## Player::steps

```rust
fn steps(&self, i: usize) -> Vec<(f32, Step)>
```

Its rhythm in a bar.

## Player::secs

```rust
fn secs(&self, bar: &Bar, s: &Step, tight: f32) -> f32
```

How long a step is held.

## Player::chords

```rust
fn chords(&mut self, voices: &[Vec<i32>])
```

All voices at once, rolled a little.

## Player::each

```rust
fn each(&mut self, voices: &[Vec<i32>], order: &[usize])
```

One voice after the other.

## Player::ground

```rust
fn ground(&self) -> Vec<i32>
```

The bass notes, by the shortest way.

## Player::low

```rust
fn low(&mut self)
```

The bass.

## Player::held

```rust
fn held(&mut self, voices: &[Vec<i32>])
```

Notes that last until the chord changes.

## play

```rust
pub fn play(layer: &Layer, style: &Style, way: &Way, score: &Score, c: Chance) -> Vec<Event>
```

Everything one player has to play.
