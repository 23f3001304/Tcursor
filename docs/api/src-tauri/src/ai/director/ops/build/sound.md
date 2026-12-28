# src-tauri/src/ai/director/ops/build/sound.rs

The op `sound`, for effects and for music, and `change` of one.

## FIELDS

```rust
pub const FIELDS: [Field; 13] = ..;
```

What the AI may say about a sound.

## PACE

```rust
const PACE: (f64, f64) = (50.0, 200.0);
```

The slowest and the fastest music, in beats a minute.

## MUSIC_ONLY

```rust
const MUSIC_ONLY: [&str; 2] = ["whole", "music"];
```

Fields that an effect does not take.

## EFFECT_ONLY

```rust
const EFFECT_ONLY: [&str; 5] = ["at", "secs", "pitch", "strength", "kind"];
```

Fields that music does not take.

## effect

```rust
fn effect(key: &str) -> Result<&'static Entry, String>
```

The effect with this key, or a refusal with the nearest ones.

## unfit

```rust
fn unfit(a: &Args, of: &[&str], what: &str) -> Result<(), String>
```

Refuses a field that belongs to the other kind of sound.

## around

```rust
fn around(at: u32, len: u32, e: &Entry) -> (u32, u32)
```

Where an effect lies so that its strongest moment is `at`. Too early in the film it gets shorter instead, because its strongest moment must not come late.

## length

```rust
fn length(a: &Args, e: &Entry) -> Result<Option<u32>, String>
```

The seconds that were asked for, checked against the shortest and the longest time of the effect.

## common

```rust
fn common(a: &Args) -> Value
```

The fields that effects and music share.

## sent

```rust
fn sent(op: &str, parts: [Value; 2]) -> Result<EditOp, String>
```

An op from its parts, without the fields that were not given.

## moment

```rust
fn moment(v: &Value, dur_ms: u32) -> Result<u32, String>
```

A time in seconds, inside the recording, as milliseconds.

## list

```rust
fn list<T>(v: &Value, key: &str, one: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String>
```

A list in which every entry is checked.

## part

```rust
fn part(v: &Value, dur_ms: u32) -> Result<Value, String>
```

`[seconds, name]` as a part of the music.

## music

```rust
fn music(with: &Map<String, Value>, dur_ms: u32) -> Result<Value, String>
```

Checks everything about the music. The edit drops music that makes no sense without a word, so the reason is given back here.

## one_at_a_time

```rust
fn one_at_a_time(f: &Facts, id: Option<&str>, span: Option<(u32, u32)>) -> Result<(), String>
```

Refuses a second music at the same time, and names the one that is there.

## sound

```rust
pub fn sound(a: &Args, f: &Facts) -> Ops
```

Adds an effect by its strongest moment, or music, for the whole video when no times are given.

## change

```rust
pub fn change(a: &Args, id: &str, f: &Facts) -> Result<EditOp, String>
```

Moves or changes one. Music that gets times of its own no longer goes with the whole video.

## SOUND_ONLY

```rust
const SOUND_ONLY: [&str; 8] = [
    "at", "secs", "pitch", "strength", "kind", "take", "whole", "music",
];
```

The fields that something that was said does not have.
