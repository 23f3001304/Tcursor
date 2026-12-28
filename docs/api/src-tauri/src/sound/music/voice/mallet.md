# src-tauri/src/sound/music/voice/mallet.rs

Bars and bells that are struck, and the electric piano.

## Struck

```rust
pub struct Struck {
    parts: [(f32, f32, f32); 5],
    halves: f32,
    soft: f32,
    knock: (f32, f32),
}
```

The partials of a bar or a bell.

## MARIMBA

```rust
pub const MARIMBA: Struck = ..;
```

Wood over tubes.

## KALIMBA

```rust
pub const KALIMBA: Struck = ..;
```

Small metal tongues.

## GLASS

```rust
pub const GLASS: Struck = ..;
```

Thin glass.

## BELL

```rust
pub const BELL: Struck = ..;
```

A small bell.

## Struck::play

```rust
pub fn play(&self, n: &Note) -> Stereo
```

The sound of a note.

## rhodes

```rust
pub fn rhodes(n: &Note) -> Stereo
```

An electric piano: a tone that is pushed by another one, harder when it is struck harder.

## sides_near

```rust
fn sides_near(pan: f32) -> (f32, f32)
```

Two sides that differ only a little.
