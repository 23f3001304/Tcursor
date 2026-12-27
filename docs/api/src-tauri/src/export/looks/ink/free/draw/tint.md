# src-tauri/src/export/looks/ink/free/draw/tint.rs

The colours of a text.

## tones

```rust
pub fn tones(all: &[String]) -> Vec<Rgb>
```

The colours that read as `#rrggbb`, or paper white when none does.

## ramp

```rust
pub fn ramp(all: &[Rgb], flow: f32, run: f32) -> Paint
```

The colours as four stops a third apart, for a texture that picks its colour from them. A single colour becomes a run from dark to light.

## blend

```rust
pub fn blend(a: Rgb, b: Rgb, p: f32) -> Rgb
```

Between two colours.

## tone

```rust
pub fn tone(own: &Option<String>, usual: Rgb) -> Rgb
```

The written colour, or `usual`.

## at

```rust
pub fn at(all: &[Rgb], t: f32, round: bool) -> Rgb
```

The colour at `t` of a run of colours. With `round` the run wraps to the start.

## Field

```rust
pub struct Field {
    pub mid: [f32; 2],
    pub half: [f32; 2],
}
```

The box a run of colours is laid over, as seen from the middle of a letter.

## over

```rust
pub fn over(o: Over) -> usize
```

`Letter`, `Word`, `Line`, `All` as 0 to 3.

## fill

```rust
pub fn fill(all: &[Rgb], ink: &Ink, run: f32, f: &Field, half: [f32; 2]) -> Paint
```

The paint of one letter: its part of a gradient at `angle` over the field, moving with `flow`.
