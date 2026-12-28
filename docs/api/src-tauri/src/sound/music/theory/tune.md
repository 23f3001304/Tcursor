# src-tauri/src/sound/music/theory/tune.rs

A tune over chords. It is built from thoughts of two bars that come back changed, so it sounds like one tune and not like single notes.

## Sung

```rust
pub struct Sung {
    pub bar: usize,
    pub beat: f32,
    pub beats: f32,
    pub note: i32,
    pub loud: f32,
}
```

One note of it.

## Thought

```rust
struct Thought {
    at: Vec<(usize, usize, f32)>,
    way: Vec<i32>,
}
```

The rhythm of two bars and the way of the notes in it.

## thought

```rust
fn thought(rhythm: &str, c: &mut Chance) -> Thought
```

Makes one up.

## Singer

```rust
pub struct Singer {
    pub key: Key,
    pub low: i32,
    pub high: i32,
}
```

The key and the range.

## Singer::on

```rust
fn on(&self, chord: &Chord, want: i32, not: Option<i32>) -> i32
```

The note of a chord that lies nearest.

## Singer::sing

```rust
fn sing(&self, t: &Thought, bar: usize, chords: &[Chord], from: i32, last: bool, out: &mut Vec<Sung>)
```

One thought over its chords. Heavy beats take notes of the chord.

## Singer::rest

```rust
pub fn rest(&self, chord: &Chord, from: i32) -> i32
```

The note to end on.

## Singer::tune

```rust
pub fn tune(&self, chords: &[Chord], rhythms: &[&str], c: &mut Chance) -> Vec<Sung>
```

The whole tune.
