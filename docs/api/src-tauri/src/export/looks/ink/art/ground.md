# src-tauri/src/export/looks/ink/art/ground.rs

The ground behind a drawing. A flat colour looks like nothing, so it lies under a lamp: lighter towards the upper left, deeper towards the lower right, and the light wanders slowly. The noise in `ink.wgsl` keeps such runs of colour free of steps.

## LAMP

```rust
const LAMP: [f32; 2] = [0.2, -0.1]
```

Where the lamp hangs, as parts of the page.

## FIELD

```rust
const FIELD: [f32; 2] = [0.95, 1.05]
```

How wide and high its light is.

## SOFT

```rust
const SOFT: f32 = 0.24
```

How soft the edge of it is, as a part of the height.

## DRIFT

```rust
const DRIFT: f32 = 0.035
```

How far it wanders.

## ROUND

```rust
const ROUND: f32 = 19.0
```

The seconds of one round.

## lit

```rust
fn lit(tone: Rgb) -> (Rgb, Rgb)
```

The colour under the lamp and away from it, in the same hue. The two stay near enough that words can be read on both.

## ground

```rust
pub fn ground(pen: &mut Pen, tone: Rgb, much: f32, lamp: f32, t: f32, within: Option<[f32; 4]>)
```

Draws it over the whole page, where it does not move with the drawing, or in the box `within`, which does. With `lamp` 0 it is one flat colour.
