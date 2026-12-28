# src-tauri/src/sound/dsp/curve.rs

How things rise and fall over time.

## STEP

```rust
pub const STEP: usize = 16;
```

So many samples share one value of a slow curve.

## falls

```rust
pub fn falls(secs: f32) -> f32
```

The factor for each sample of something that falls to a third in this time.

## smooth

```rust
pub fn smooth(x: f32) -> f32
```

From 0 to 1 without a corner at either end.

## Env

```rust
pub struct Env {
    pub rise: f32,
    pub fall: f32,
    pub hold: f32,
    pub leave: f32,
}
```

How loud a held note is over its life.

## Env::held

```rust
fn held(&self, t: f32) -> f32
```

While it is held.

## Env::at

```rust
pub fn at(&self, t: f32, len: f32) -> f32
```

At any moment, also after it was let go.

## Env::tail

```rust
pub fn tail(&self) -> f32
```

How long it can still be heard after that.

## along

```rust
pub fn along(n: usize, of: impl Fn(f32) -> f32, mut each: impl FnMut(usize, f32))
```

Asks a slow curve every 16 samples and goes straight in between.

## edges

```rust
pub fn edges(x: &mut [f32], rise: f32, leave: f32)
```

Lets the first and the last bit come and go, against clicks.
