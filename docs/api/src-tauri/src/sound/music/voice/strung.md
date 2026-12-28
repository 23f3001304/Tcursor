# src-tauri/src/sound/music/voice/strung.rs

Struck and plucked strings, made of their partials. Each partial has its own pitch, a little too high like on a real string, and its own time to fall.

## Strung

```rust
pub struct Strung {
    at: f32,
    slope: f32,
    dull: f32,
    bright: f32,
    ring: f32,
    sink: f32,
    stiff: f32,
    twin: f32,
    touch: f32,
    touch_hz: f32,
    rise: f32,
    pub leave: f32,
}
```

What makes one string different from another.

## FELT

```rust
pub const FELT: Strung = ..;
```

A piano with felt before the hammers.

## PIANO

```rust
pub const PIANO: Strung = ..;
```

A piano.

## NYLON

```rust
pub const NYLON: Strung = ..;
```

A guitar with nylon strings.

## PIZZ

```rust
pub const PIZZ: Strung = ..;
```

A plucked violin.

## UPRIGHT

```rust
pub const UPRIGHT: Strung = ..;
```

A double bass, plucked.

## Strung::play

```rust
pub fn play(&self, n: &Note) -> Stereo
```

The sound of a note.

## Strung::finish

```rust
fn finish(&self, n: &Note, out: &mut Stereo, c: &mut crate::sound::dsp::chance::Chance) -> Stereo
```

The knock, the body and the two sides.
