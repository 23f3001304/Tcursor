# src-tauri/src/export/looks/solid/light/tone.rs

From light to the colours of a screen and back, and a few fast sums.

## log2

```rust
pub fn log2(v: f32) -> f32
```

The two below are not the exact ones but near enough, without a jump, and much faster.

## exp2

```rust
pub fn exp2(v: f32) -> f32
```

See `log2`.

## within

```rust
pub fn within(v: f32, most: f32) -> f32
```

A number from 0 to `most`, whatever comes in.

## linear

```rust
pub fn linear(v: f32) -> f32
```

A colour of a screen as an amount of light.

## encoded

```rust
pub fn encoded(v: f32) -> f32
```

An amount of light as a colour of a screen, from a table.

## eased

```rust
pub fn eased(v: f32, knee: f32, top: f32) -> f32
```

Light goes up in a straight line and bends before it would wash a colour out.

## shown

```rust
pub fn shown(c: P3) -> P3
```

From light to what a screen shows. Something very bright keeps its colour and only slowly turns white.
