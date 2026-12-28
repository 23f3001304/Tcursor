# src-tauri/src/export/looks/ink/art/picture/marks.rs

The places of a picture that are pointed out.

## YELLOW

```rust
const YELLOW: Rgb = hex(0xffe14d);
```

The felt pen without a `tone`.

## LEAST

```rust
const LEAST: f32 = 0.05;
```

The least seconds in which marks come.

## come

```rust
pub fn come(p: &Part, l: &Live, kind: Marks) -> f32
```

How far the marks of a kind have come, 0 to 1. The picture gets darker with those in focus.

## swept

```rust
fn swept(boxes: &[[f32; 4]], much: f32) -> Vec<f32>
```

How much of each box is done by a pen that goes from the first to the last at one speed.

## name

```rust
fn name(pen: &mut Pen, l: &Live, text: &str, [x, y]: [f32; 2], size: f32, tone: Rgb)
```

A name on a plate, with its lower left corner at `x`, `y`.

## frame

```rust
fn frame(pen: &mut Pen, l: &Live, b: [f32; 4], tone: Rgb, (q, text): (f32, &str))
```

A frame that closes in on its place, with its name.

## draw

```rust
pub fn draw(pen: &mut Pen, p: &Part, l: &Live, at: &Laid, how: &Print, lay: &dyn Fn(&mut Pen, &Print))
```

All marks of a picture. `lay` draws the picture once more inside of a mark: tinted for a felt pen, so that dark letters stay dark, and as it is for a place in focus.
