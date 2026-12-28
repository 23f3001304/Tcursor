# src-tauri/src/export/looks/ink/art/stage/seen/name.rs

A stage that stands still is drawn once. Its picture is kept under a number of everything that can be seen in it.

## Sum

```rust
pub struct Sum(u64);
```

A running hash.

## Sum::new

Begins from a number.

## Sum::add

Adds one number.

## Sum::numbers

Adds floats by their bits.

## Sum::with

```rust
pub fn with(mut self, v: u64) -> u64
```

The hash with one more number.

## Sum::end

The hash.

## key

```rust
pub fn key(id: &str, i: usize) -> u64
```

The number of a part by its name and of which copy it is.

## thing

What counts of one thing: its points, the number of its faces, its place and its skin.

## of

```rust
pub fn of(scene: &Scene, seen: u64, [w, h]: [usize; 2], on: &Window) -> u64
```

The number of a picture. INVARIANT: two scenes that look different do not share it. `seen` stands for the pictures from the shelf that lie on the things, since their pixels are not hashed here.

## Kept

The pictures in a newer and an older half, with the bytes of the newer.

## HALF

```rust
const HALF: usize = 96 << 20;
```

When the newer half holds more bytes, it becomes the older one.

## kept

```rust
pub fn kept(name: u64, draw: impl FnOnce() -> Image) -> Arc<Image>
```

The picture of a number, drawn only when it is not kept. It is drawn without holding the lock.
