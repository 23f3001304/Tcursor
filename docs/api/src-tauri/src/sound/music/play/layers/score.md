# src-tauri/src/sound/music/play/layers/score.rs

The chords of a piece.

## Score

```rust
pub struct Score {
    pub key: Key,
    pub chords: Vec<Chord>,
    pub new: Vec<bool>,
    pub last: Chord,
}
```

The key, one chord for each bar, and the last one.

## home

```rust
pub fn home(style: &Style, wish: Option<Key>, c: &mut Chance) -> Key
```

The key of a piece. A wish for the other kind of scale gets the key with the same notes.

## Score::write

```rust
pub fn write(style: &Style, way: &Way, key: Key, c: &mut Chance) -> Score
```

Chooses the rows of chords and lets the last bars lead home.

## Score::held

```rust
pub fn held(&self, i: usize) -> usize
```

How many bars a chord lasts.
