# src-tauri/src/sound/effects/small/touch.rs

Buttons, keys and a camera. Each is a few very short knocks of a small body.

## Snap

```rust
struct Snap {
    noise: f32,
    fall: f32,
    over: f32,
    parts: [(f32, f32, f32); 4],
}
```

One knock: its pitch, its body and how fast it is gone.

## snap

```rust
fn snap(c: &mut Chance, up: f32, s: &Snap) -> Vec<f32>
```

Adds a knock.

## room

```rust
fn room(m: &Make, mut out: Stereo) -> Stereo
```

The small desk around it.

## tick

```rust
pub fn tick(m: &Make) -> Stereo
```

`tick`.

## button

```rust
fn button(down: bool, much: f32) -> Snap
```

The two halves of a click, down and up.

## click

```rust
pub fn click(m: &Make) -> Stereo
```

`click`.

## cap

```rust
fn cap(big: bool, down: bool, much: f32) -> Snap
```

One key cap. The large keys sound lower.

## press

```rust
fn press(out: &mut Stereo, c: &mut Chance, m: &Make, at: f32, big: bool, loud: f32)
```

Adds one press of a key.

## key

```rust
pub fn key(m: &Make) -> Stereo
```

`key`.

## typing

```rust
pub fn typing(m: &Make) -> Stereo
```

`typing`: many keys in the rhythm of a hand, with small stops between words. It lasts as long as its block.

## shutter

```rust
pub fn shutter(m: &Make) -> Stereo
```

`shutter`: the two curtains of a camera.
