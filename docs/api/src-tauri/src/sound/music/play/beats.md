# src-tauri/src/sound/music/play/beats.rs

The drums, the fills, and what marks a change.

## drum

```rust
fn drum(drum: Drum, at: f32, loud: f32, db: f32, pan: f32, take: u32) -> Event
```

One hit.

## effect

```rust
fn effect(kind: &'static str, at: f32, secs: f32, loud: f32, db: f32) -> Event
```

One of the film's own effects.

## line

```rust
fn line(b: &Beat, style: &Style, way: &Way, c: &mut Chance, out: &mut Vec<Event>)
```

The rhythm of one drum over the whole piece. The deep drum is silent for a beat before something louder.

## changes

```rust
fn changes(style: &Style, way: &Way, out: &mut Vec<Event>)
```

Fills, a reversed cymbal before a change, a riser after a build, and the first beat of what follows.

## struck

```rust
fn struck(style: &Style, at: f32, loud: f32, out: &mut Vec<Event>)
```

Marks a moment, stronger in a style with large drums.

## play

```rust
pub fn play(style: &Style, way: &Way, seed: u64) -> Vec<Event>
```

All of it.
