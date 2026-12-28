# src-tauri/src/ai/director/check/heard.rs

What a film sounds like, by rules, since the AI cannot hear it.

## FAST_MS

```rust
const FAST_MS: u32 = 500;
```

A zoom that arrives within this time is a fast move.

## FAST_MOVES

```rust
const FAST_MOVES: usize = 3;
```

From this many on, silence is worth a word.

## ROW

```rust
const ROW: usize = 6;
```

So many sounds close together are too many.

## CLOSE_MS

```rust
const CLOSE_MS: u32 = 1_250;
```

How close that is, in the finished video.

## audible

```rust
fn audible(doc: &EditDoc) -> impl Iterator<Item = &SoundItem>
```

Sounds that are not muted.

## silent

```rust
pub fn silent(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

A film with fast zooms and change-overs and without any sound.

## rattling

```rust
pub fn rattling(doc: &EditDoc, clock: &Clock) -> Vec<String>
```

A row of effects, about one every second. A bed that fills its block, such as a hum, does not count.
