# src-tauri/src/export/looks/ink/art/mod.rs

Draws a graphic with the pen. It is the story and the ink of the look `graphic`: `tell` says what happens to the video behind it, `ink` draws the ground and the parts.

The way of one frame:

1. The ground, if `behind.tone` names one, under a light (`ground.md`).
2. The sheet is scaled and centred on the page, or on the window when `hold` is `window`.
3. `part::sheet` draws the parts, each for this moment (`live.md`).

## counted_tests

Tests of tables, beats, bands and sheets that take the shape of the picture.

## cam

The camera over the sheet. See `cam/mod.md`.

## area

The room a drawing takes. See `area.md`.

## chart

The charts. See `chart/mod.md`.

## draw

Shapes, lines and words. See `draw/mod.md`.

## ground

The ground and its light. See `ground.md`.

## live

Time, copies and formulas. See `live.md`.

## part

The parts and their coming and going. See `part/mod.md`.

## picture

Things from the shelf. See `picture.md`.

## places

Where parts stand. See `places.md`.

## stage

Solid things in a room. See `stage/mod.md`.

## ROOM

```rust
const ROOM: [f32; 2] = [0.88, 0.84];
```

The most of the picture's width and height that a drawing takes with `fit` `inside`.

## WINDOW

```rust
const WINDOW: f32 = 864.0;
```

For a drawing on the window, the units of the window's shorter side, so that it is scaled the same at every window size.

## FADE

```rust
const FADE: f32 = 0.35;
```

The seconds of the fade at the end of a drawing without its own `go`. It is at most 0.3 of the block.

## HIDES

```rust
const HIDES: [f32; 3] = [0.35, 0.4, 0.3];
```

For a ground that hides the whole recording: the seconds it takes to come, the seconds it takes to go, and how much earlier the drawing on it is gone. Without this the recording would shine through a drawing that is still there.

## hides

```rust
fn hides(len: f32) -> [f32; 3]
```

`HIDES` for a block of `len` seconds. Blocks under two seconds get less of it.

## hidden

```rust
fn hidden(b: &Behind, (t, len): (f32, f32), open: (bool, bool)) -> f32
```

How much of such a ground is there at `t` of `len` seconds. It comes fast and goes last. An open end does not fade.

## lasts

```rust
fn lasts(b: &Behind, len: f32, open: (bool, bool)) -> f32
```

How long the drawing is there: the whole block, or a little less on a ground that hides everything and goes at the end.

## fading

```rust
fn fading(len: f32) -> Move
```

How a drawing without its own `go` leaves.

## unit

```rust
pub fn unit(art: &Art, page: [f32; 2]) -> f32
```

How large one unit of the sheet is, in the units of `page`. `cover` fills the page, a drawing on the window fits into it, and any other fits into `ROOM` of it.

## there

```rust
fn there(n: &Now) -> f32
```

How much of the background treatment is on, 0 to 1. It comes and goes over 0.6 s, at most 0.4 of the block. An open end (`plan/live.md`) does not fade.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The blur, darkness and push back of `behind`. A drawing pushed back shrinks the video by up to 18%. While something goes on from the drawing before, these go over from what that one did.

## floor

```rust
fn floor(pen: &mut Pen, art: &Art, much: f32, t: f32, within: Option<places::Frame>)
```

The ground of a drawing. The colour `ground` of a set of colours is lit by itself, any other only with `behind.light`. `within` is the box of a drawing that lies in another one.

## fit

```rust
fn fit<'a>(art: &'a Art, pen: &Pen, n: &Now) -> Cow<'a, Art>
```

The drawing in the shape of what it fills: the window or the picture.

## ink

```rust
pub fn ink(pen: &mut Pen, n: &Now, _: &State)
```

Draws one frame, twice when the shutter is open for a while (`Art::blur`). A drawing that lies on the picture with `fit` `inside` makes room for the captions that are on during the block. When there is anything solid in it, a pen that scouts goes over both times first, so that a stage gets one picture for them.

## OPEN

```rust
const OPEN: f32 = 0.5;
```

How much of a frame the shutter is open when a drawing has a camera.

## drawn

```rust
fn drawn(pen: &mut Pen, art: &Art, n: &Now, aside: f32)
```

The drawing as it is `aside` seconds beside the middle of the frame, with its ground. While something goes on from the drawing before, the ground of that one lies below and gives way.

When a hard cut follows (`stays`) the drawing does not fade out by itself. An exit the user gave it still plays.

## on_page

```rust
fn on_page<'a>(pen: &mut Pen, art: &'a Art, n: &Now<'a>, aside: f32, ties: Ties<'a>)
```

Its sheet on the page, without the ground. It is also how a drawing is run again for the one after it.
