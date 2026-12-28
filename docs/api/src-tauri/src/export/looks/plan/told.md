# src-tauri/src/export/looks/plan/told.rs

Collects what the renderer knows about a frame and asks each live look's story about it.

## HIT_SECS

```rust
pub const HIT_SECS: f32 = 2.6;
```

How long a click stays in `hits`.

## Moment

```rust
pub struct Moment<'a> { .. }
```

What the renderer knows about one output frame: sizes, time, scene, camera, pointer, clicks, captions, the share of the height captions take (`lines`), whether the scene shows a webcam, and the size of the webcam's picture (`face`), which a drawing can show even when the scene does not. `guard` holds the flashes of the whole film, already kept to the rule (`made/time/flash.md`).

## Moment::part_of

```rust
fn part_of(&self, u: &Units, [x, y, w, h]: [f32; 4]) -> [f32; 4]
```

A box saved as a share of the recording, as four edges in window units.

## Told

```rust
pub struct Told<'a> { pub live: Live<'a>, pub o: Opts<'a>, pub state: State, pub hits: Vec<Hit>, pub stills: [usize; 2], pub shows: Vec<Film>, pub moments: Vec<u32>, pub last: usize, pub speed: P2, pub flash: f32, .. }
```

One live look with everything its story said. `stills` is where its own stills start in the frame's list, and how many there are. `shows` is what its drawing shows of the recording, `moments` the milliseconds among that, which become its stills, and `last` the layer of the webcam. `speed` is how fast the pointer moves, in window units a second. `flash` is how bright the flash of a written effect may be now.

## Told::of

```rust
pub fn of(live: Live<'a>, m: &Moment<'a>, units: Units) -> Told<'a>
```

Builds the story's input and runs it. For a pointing look `follow` does not follow the pointer: it stays at the first click inside the block, or else at the click closest to the block's middle, so the mark stands still.

## Told::now

```rust
pub fn now(&self) -> Now<'_>
```

The view a story or ink drawing reads. `lines` is 0 when nothing is spoken during the block. INVARIANT: it is the same all through a block, or what makes room for captions would jump.

## Told::show

```rust
pub fn show(&self) -> f32
```

How much of the look shows. It only keeps the ends of a block clean; a change-over always shows fully, and so does a written effect without a shape, which comes and goes in its own way.

## Told::takes

```rust
pub fn takes(&self, over: f32) -> f32
```

How far a window shape has taken over from what was there before it. It goes a little slower over another shape or a tilted window; `over` is how much there is of that.

## Told::is_shape

```rust
pub fn is_shape(&self) -> bool
```

Whether the look gives the window a shape of its own. A written effect does so only if it has sheets.

## Told::lifted

```rust
pub fn lifted(&self) -> f32
```

How far the window has left the wall, which sets its shadow.

## speed

```rust
fn speed(m: &Moment, u: &Units) -> P2
```

The pointer's speed from where it was a frame before. 0 when that is not known.

## Moment::units

```rust
pub fn units(&self) -> Units
```

The window units of this frame.

## Told::place

```rust
pub fn place(&self) -> Place
```

Where the look's gear works, from the catalogue.

## Moment::moments_for

```rust
fn moments_for(&self, look: &Look) -> Vec<u32>
```

Moments of the film a look shows without anybody having chosen them: those of a graphic, or four for a written effect that shows moments (`MOMENTS`, as parts of the film).
