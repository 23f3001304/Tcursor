# src-tauri/src/sound/dsp/chance.rs

Chance with a seed of its own, so a sound is the same every time.

## Chance

```rust
pub struct Chance(u64);
```

A fast generator (xorshift) with a state of 64 bits.

## Chance::new

```rust
pub fn new(seed: u64) -> Self
```

Starts from a number.

## Chance::of

```rust
pub fn of(name: &str, seed: u64) -> Self
```

Starts from a name and a number, so two sounds with the same number differ.

## Chance::bits

```rust
pub fn bits(&mut self) -> u64
```

The next 64 bits.

## Chance::unit

```rust
pub fn unit(&mut self) -> f32
```

From 0 to 1.

## Chance::both

```rust
pub fn both(&mut self) -> f32
```

From -1 to 1, which is white noise.

## Chance::within

```rust
pub fn within(&mut self, lo: f32, hi: f32) -> f32
```

Between two values.

## Chance::often

```rust
pub fn often(&mut self, part: f32) -> bool
```

True for this part of the calls.

## Chance::below

```rust
pub fn below(&mut self, n: usize) -> usize
```

A whole number under `n`.

## Pink

```rust
pub struct Pink([f32; 3]);
```

Turns white noise into pink noise, which falls by 3 dB an octave.

## Pink::next

```rust
pub fn next(&mut self, white: f32) -> f32
```

The next sample.
