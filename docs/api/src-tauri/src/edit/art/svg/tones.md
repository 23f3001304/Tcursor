# src-tauri/src/edit/art/svg/tones.rs

The colours, lengths and transforms of SVG. The colour names of CSS are in `names.txt` beside this file, as pairs of a name and six hex digits.

## named

A CSS colour name as `#rrggbb`.

## length

```rust
pub fn length(s: &str) -> Option<f32>
```

A length in pixels. `pt`, `mm`, `cm`, `in`, `em` and `rem` are converted, with 16 pixels to an em. A percentage gives `None`, and an unknown unit counts as pixels.

## numbers

The numbers of a list parted by commas or space.

## colour

```rust
pub fn colour(s: &str) -> Option<(String, f32)>
```

A colour as `#rrggbb` or `#rgb` with its opacity. `none` and `transparent` give an empty colour with 0, and `currentColor` gives the tone `ink`. `#rrggbbaa` keeps its alpha, `#rgba` is taken as opaque. `rgb()` and `rgba()` are read, and colour names.

## moves

```rust
pub fn moves(s: &str) -> Matrix
```

A `transform` attribute as one matrix. Unknown functions are ignored.

## pairs

The points of a `polyline` or `polygon`.

## box_of

A `viewBox`, if it has four numbers and a size above 0.
