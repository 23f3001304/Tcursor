# src-tauri/src/sound/effects/mod.rs

The 28 single sounds. Each has a function that makes it, and a level that was set against the others.

## MAKERS

```rust
const MAKERS: [(&str, Maker, f32); 28] = ..;
```

The list: name, function, and how loud its highest point is.

## RANGE_DB

```rust
const RANGE_DB: f32 = 9.0;
```

How many decibels lie between the softest and the strongest.

## maker

```rust
fn maker(kind: &str) -> Option<&'static (&'static str, Maker, f32)>
```

The row of a sound.

## make

```rust
pub fn make(kind: &str, m: &Make) -> Option<Stereo>
```

Makes a sound: its own function, then the level for its strength, a limiter, and silence at both ends.

## ends

```rust
fn ends(x: &mut Stereo)
```

Lets the last twelve thousandths of a second go out, so a shortened sound does not stop with a click.
