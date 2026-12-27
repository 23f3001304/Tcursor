# src-tauri/src/edit/made/parts/mod.rs

The two kinds of step an effect is built from, and the limits of sheets.

## MOST_SHEETS

The most sheets one part may have (400).

## MOST_CELLS

The most grid cells all sheets of one part may have together (60000).

## Part

```rust
pub enum Part { Pixels(Box<Pixels>), Sheets(Box<Sheets>) }
```

One step of an effect. In JSON it is `{"pixels": {...}}` or `{"sheets": {...}}`.

## Stage

```rust
pub enum Stage { Frame, Place, Colour }
```

When a formula is worked out: once for the frame, for the place before anything is seen, or for the colour after it. This decides which names it may use.

## Given

```rust
pub type Given<'a> = (&'static str, &'a str, Stage);
```

A formula with the key it has in a part.
