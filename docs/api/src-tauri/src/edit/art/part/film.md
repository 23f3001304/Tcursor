# src-tauri/src/edit/art/part/film.rs

What only counts for a `picture`: what it shows when it is nothing from the shelf, which part of it is seen, its tint, and the places that are pointed out on it. In JSON all these keys lie in the part itself (`Part::shown` is flattened).

## Film

```rust
pub enum Film { Screen, Cam, Moment(u32) }
```

A picture of the recording: the window as it is recorded, the webcam, or one moment by its millisecond in the recording.

## SIGN

```rust
pub const SIGN: char = '@';
```

The sign with which these begin in `asset`. Nothing from the shelf begins with it.

## film

```rust
pub fn film(asset: &str) -> Option<Film>
```

Reads `@screen`, `@cam` and a second such as `@12.5`. `None` for everything else.

## See

```rust
pub struct See { pub x: Option<Num>, pub y: Option<Num>, pub w: Option<Num>, pub h: Option<Num>, pub zoom: Option<Num> }
```

The part of a picture that fills its box, in shares of the picture. Each number can move, which makes a push into the picture.

## Tint

```rust
pub struct Tint { pub tones: Vec<String>, pub much: f32 }
```

One tone: from black to it. Two: the first for what is dark, the second for what is light. `much` is how much of its own colours the picture loses, 1 by default.

## Marks

```rust
pub enum Marks { Marker, Under, Frame, Focus }
```

The kinds of `Mark`: a felt pen that runs over words, a line under them, a frame with a name, and a place that stays bright while the rest gets dark.

## Mark

```rust
pub struct Mark {
    pub kind: Marks,
    pub on: Vec<[f32; 4]>,
    pub tone: String,
    pub at: When,
    pub secs: f32,
    pub names: Vec<String>,
}
```

Places of a picture. `on` are their boxes (left, top, width, height in shares of the picture) in reading order. They begin `at` seconds after the start of the drawing and are all there `secs` later.

## MAX_MARKS

```rust
pub const MAX_MARKS: usize = 8;
```

The most groups of marks on one picture.

## MAX_PLACES

```rust
pub const MAX_PLACES: usize = 24;
```

The most places in one group.

## MAX_MOMENTS

```rust
pub const MAX_MOMENTS: usize = 8;
```

The most moments of the recording in one drawing. Each is a still on the graphics card.

## Shown

```rust
pub struct Shown { pub see: Option<See>, pub tint: Option<Tint>, pub tube: Option<Num>, pub marks: Vec<Mark>, pub only: String }
```

All of it together. `tube` is how much the picture looks like an old television, 0 to 1. `only` is the id of an object: the picture then shows that alone, with nothing around it. `line` and `thick` of the part put an even line around it and `shade` a shadow under it.

## Shown::numbers

```rust
pub fn numbers(&mut self) -> Vec<Bound<'_>>
```

Its moving numbers with their bounds, for `Part::numbers`.

## Shown::tidy

```rust
pub fn tidy(&mut self)
```

Bounds the times and leaves out marks without a size.
