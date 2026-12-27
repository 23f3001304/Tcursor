# src-tauri/src/export/looks/ink/free/measure.rs

Measures a text: how long it can be read and how much room it takes.

## LOOKS

```rust
const LOOKS: f32 = 20.0;
```

Moments checked per second.

## MOST

```rust
const MOST: f32 = 0.9;
```

The share of letters that must be clear for a moment to count.

## Reading

```rust
pub struct Reading {
    pub clear: f32,
    pub needs: f32,
}
```

Seconds during which the words can be read, and seconds a viewer needs to read them.

## clear

```rust
fn clear(four: &Four) -> bool
```

Whether a letter could be read at this moment: visible, about upright, in place in its word, not blurred, not replaced by wrong signs and of a sensible size.

## count

```rust
fn count(n: usize) -> f32
```

A count as `f32`.

## reading

```rust
pub fn reading(w: &Words, ground: &Ground, len: f32) -> Reading
```

Plays the text and adds up both times over all turnouts. A group of words needs 0.3 s plus 0.25 s for each word, at least 0.8 s. A single word shown alone needs 0.16 s.

## area

```rust
pub fn area(w: &Words, ground: &Ground, len: f32) -> [f32; 4]
```

The box of the text at rest as left, top, right, bottom, in shares of the ground. The turn of the whole text is not included.
