# src-tauri/src/export/looks/made/values.rs

The numbers a written effect reads in one frame. Lengths are in picture heights from the middle, y down, so an effect looks the same at every output size. Times are in seconds. The order of the numbers is the order of `EVERY`, and the generated code reads them from the rows behind the tones.

## TONES

```rust
const TONES: usize = 6;
```

The most colours of an effect that are passed to the shader.

## SHEET

```rust
const SHEET: usize = 14;
```

Where the rows about sheets start, counted from the point rows.

## GROUND

The second number behind the last of `EVERY`: how much of the flat colour under the sheets shows (`Made::ground`).

## BARE

The third number behind the last of `EVERY`: 1 when a change-over has nothing to come from, 2 when it has nothing to go to, 3 for both (`Live::open`). The shader then leaves out the blend with that clip.

## Eye

```rust
pub struct Eye<'a> {
    pub geo: &'a Geo,
    pub map: &'a Mat,
    pub space: bool,
}
```

Where the effect looks from. Normally at the finished picture through `map`. With `space` the window stands in space and places are measured on the window alone, with the zoom applied at the end.

## Eye::at

```rust
fn at(&self, p: P2) -> P2
```

A point in window units as picture heights from the middle.

## Eye::scale

```rust
fn scale(&self) -> f32
```

How many picture heights one window unit is.

## there

```rust
fn there(m: &Made, run: f32, len: f32, whole: bool) -> f32
```

How far the effect is in, 0 to 1, from its `come` and `go` times and easing. In a block too short for both they are shortened. An effect on the whole video is always 1.

## chosen

```rust
fn chosen(t: &Told, rect: [f32; 4], eye: &Eye) -> [P2; 2]
```

Two corners of the area the effect is about: the box of the words for a text, else the chosen part of the window.

## every

```rust
fn every(t: &Told, m: &Made, eye: &Eye) -> [f32; EVERY.len()]
```

The values of `EVERY` for this frame. With `fps` above 0 the clock moves in steps, like drawn animation. A missing click is at the pointer with an age of 100 seconds.

## usual

```rust
fn usual(d: &Drawn, all: &[f32], eye: &Eye) -> [f32; 3]
```

Width, height and corner of a sheet when the effect does not say: the window's size for the window, stills and tones, else the picture.

## sheet

```rust
fn sheet(u: &mut U, d: &Drawn, m: &Made, part: &Part, all: &[f32], eye: &Eye)
```

Writes the rows of a sheets part: size, corner, count, light and shade, rotation and position, and the focal length from the camera angle `eye`. Corners are only rounded when the whole picture lies on the sheet (no `pu` or `pv`).

## numbers

```rust
pub fn numbers(u: &mut U, t: &Told, m: &Made, nth: usize, d: &Drawn, eye: Eye)
```

Fills `u` for part `nth`: tones, the `EVERY` values, up to 8 knob values and, for sheets, the sheet rows. A part with the words takes their opacity and brightness. One that only looks at them, such as their shadow or their light, takes the opacity. All others take neither.

## in_middle

```rust
pub fn in_middle(t: &Told, d: &Drawn, eye: &Eye) -> Option<Words>
```

The words of a part drawn upright in the middle, for effects that take them apart: such a part sees them unturned, and `leans` puts the sheets where the words are.

## leans

```rust
fn leans(t: &Told) -> Mat
```

The move, turn and lean of the text's box, laid over the sheets of its effect.
