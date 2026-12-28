# src-tauri/src/ai/director/check/rhythm/grid.rs

One small picture of a film as blocks: what is in them, and where on the picture something is.

## ALONG

```rust
const ALONG: u32 = 96;
```

Blocks along the longer side. `FIELD` times `FIELD` of them make one field of the layout.

## SEEN

```rust
const SEEN: u8 = 20;
```

How far the values of one channel lie apart in a block that holds something. A soft ground does not count.

## Moment

```rust
pub struct Moment
```

`filled` is how much of the picture holds something.

## Moment::moved

```rust
pub fn moved(&self, next: &Moment) -> f32
```

How much of the picture is another one in the next moment.

## Moment::like

```rust
pub fn like(&self, o: &Moment) -> f32
```

How far two pictures have their things at the same places, whatever these are.
