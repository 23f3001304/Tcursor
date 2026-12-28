# src-tauri/src/sound/music/theory/mod.rs

Keys and scales. `chord` reads chords, `voicing` leads voices, `tune` sings.

## MAJOR

```rust
pub const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
```

The steps of a major scale in half tones.

## MINOR

```rust
pub const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
```

The steps of a minor scale.

## Key

```rust
pub struct Key {
    pub root: i32,
    pub minor: bool,
}
```

The ground note and whether it is minor.

## Key::read

```rust
pub fn read(text: &str) -> Option<Self>
```

Reads a key as people write it: "D", "F# minor", "Bbm".

## Key::name

```rust
pub fn name(&self) -> String
```

Its name.

## Key::steps

```rust
pub fn steps(&self) -> [i32; 7]
```

Its scale.

## Key::down_to

```rust
pub fn down_to(&self, note: i32) -> i32
```

The next note of the scale at or below a note.

## Key::step

```rust
pub fn step(&self, note: i32, by: i32) -> i32
```

So many steps further in the scale.
