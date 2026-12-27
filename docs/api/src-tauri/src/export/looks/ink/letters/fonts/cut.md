# src-tauri/src/export/looks/ink/letters/fonts/cut.rs

Cuts of the variable font: one weight, width, slant and roundness.

## Axes

```rust
pub struct Axes {
    pub weight: f32,
    pub width: f32,
    pub slant: f32,
    pub round: f32,
}
```

Weight 1 to 1000, width in percent of normal (25 to 151), slant in degrees (0 to 10) and round ends 0 to 1.

## WEIGHT

```rust
pub const WEIGHT: [f32; 2] = [1.0, 1000.0];
```

The weight range.

## WIDTH

```rust
pub const WIDTH: [f32; 2] = [25.0, 151.0];
```

The width range.

## SLANT

```rust
pub const SLANT: f32 = 10.0;
```

The largest slant.

## HEADLINE

```rust
const HEADLINE: f32 = 144.0;
```

The optical size used. Letters in a video are large, so the headline forms fit.

## Axes::within

```rust
pub fn within(self) -> Axes
```

The values limited to their ranges. A value that is not finite becomes the normal one.

## Cut

```rust
pub struct Cut(pub u32);
```

The axes rounded to small steps and packed, so letters that look alike are kept once. `Cut(0)` means a font with only one cut.

## STEPS

```rust
const STEPS: [f32; 4] = [2.0, 0.25, 0.5, 1.0 / 15.0];
```

Step sizes for weight, width, slant and roundness.

## BITS

```rust
const BITS: [u32; 4] = [9, 9, 5, 4];
```

Bits for each of them.

## CUT_BITS

```rust
pub const CUT_BITS: u32 = 28;
```

Bits a `Cut` uses: these plus a marker bit. The atlas key relies on it.

## Cut::of

```rust
pub fn of(a: Axes) -> Cut
```

Packs the axes.

## Cut::axes

```rust
pub fn axes(self) -> Axes
```

The rounded axes back.

## Cut::plain

```rust
pub fn plain(self) -> bool
```

Whether it is `Cut(0)`.

## flexes

```rust
pub fn flexes(i: usize) -> bool
```

Whether font file `i` is one of the two variable ones.

## cut_to

```rust
pub fn cut_to(i: usize, a: Axes) -> Option<FontRef<'static>>
```

The variable font `i` with its axes set. `None` for other fonts.
