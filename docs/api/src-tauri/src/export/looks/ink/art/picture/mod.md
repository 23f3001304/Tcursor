# src-tauri/src/export/looks/ink/art/picture/mod.rs

A `picture` part: something from the shelf, or a picture of the recording. It keeps its proportions inside of the part's box, or fills the box and is cut when `clip`, `see` or `tube` is set. A drawing from the shelf is drawn part by part, with its own time.

## DEEP

```rust
pub const DEEP: u8 = 4;
```

How many drawings may lie in each other. This ends a drawing that holds itself.

## WIDE

How far the shader looks around a point of a picture that is out of focus, as a part of `soft`.

## REST

```rust
const REST: f32 = 0.3;
```

How bright the rest of a picture stays around places in focus.

## inner

```rust
fn inner(pen: &mut Pen, art: &Art, l: &Live, at: Frame, (cut, round): (bool, f32), t: f32)
```

A drawing inside of a drawing, at its second `t`. Its `come` plays. It does not leave by itself, it goes with its part. It stands whole in the box, or fills it when `cut` is true. One with a camera or a ground of its own fills its box and ends at its edges. Its `fit` and `hold` are not used. The row, the number and the chance of a copy around it are known in it too.

## worn

```rust
pub fn worn<'a>(art: &'a Art, around: &Art) -> Cow<'a, Art>
```

A drawing as it looks within another one. Without a style of its own it takes the style, the letters and the named colours of the outer one.

## graphic

```rust
pub fn graphic(pen: &mut Pen, p: &Part, l: &Live, at: Frame, t: f32)
```

A `graphic` part: the drawing in `art`. `play` is its second, as for a moving picture.

## From

```rust
enum From { Shelf(String, u32, Arc<Image>), Film(usize) }
```

Where the pixels come from: a file with its frame, or a layer of the recording.

## From::of

```rust
fn of(p: &Part, l: &Live, t: f32) -> Option<(From, [f32; 2])>
```

The source of a part and its size. `None` when it is gone or the project has no webcam.

## From::lay

```rust
fn lay(&self, pen: &mut Pen, on: Frame, how: &Print)
```

Lays the picture on the page.

## From::shade

```rust
fn shade(&self, pen: &mut Pen, on: Frame, much: f32)
```

The shadow of a picture's own outline, for one that is not cut.

## around

```rust
fn around(size: [usize; 2], [x, y, w, h]: Frame, by: u32, framed: bool) -> Frame
```

Where a picture that is `by` times smaller lies, with the clear texels around it, so that the same is seen at the same place.

## dressed

```rust
fn dressed(p: &Part, l: &Live, at: &Laid) -> Print
```

The tint, the softness and the tube of a part.

## picture

```rust
pub fn picture(pen: &mut Pen, p: &Part, l: &Live, at: Frame, t: f32)
```

`t` is the seconds since the part came, which `play` overrides. `round` rounds the corners. `shade` draws a box shadow for a cut picture, else a shadow of the picture's own outline. The marks come last.

## From::rim

```rust
fn rim(&self, pen: &mut Pen, on: Frame, wide: f32, light: [f32; 3])
```

An even line around a cut-out, as wide as `thick`, like the paper around a sticker.
