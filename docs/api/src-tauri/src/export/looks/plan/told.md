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

What the renderer knows about one output frame: sizes, time, scene, camera, pointer, clicks, captions and whether there is a webcam.

## Moment::part_of

```rust
fn part_of(&self, u: &Units, [x, y, w, h]: [f32; 4]) -> [f32; 4]
```

A box saved as a share of the recording, as four edges in window units.

## Told

```rust
pub struct Told<'a> { pub live: Live<'a>, pub o: Opts<'a>, pub state: State, pub hits: Vec<Hit>, pub stills: [usize; 2], pub speed: P2, .. }
```

One live look with everything its story said. `stills` is where its own stills start in the frame's list, and how many there are. `speed` is how fast the pointer moves, in window units a second.

## Told::of

```rust
pub fn of(live: Live<'a>, m: &Moment<'a>, units: Units) -> Told<'a>
```

Builds the story's input and runs it. For a pointing look `follow` does not follow the pointer: it stays at the first click inside the block, or else at the click closest to the block's middle, so the mark stands still.

## Told::now

```rust
pub fn now(&self) -> Now<'_>
```

The view a story or ink drawing reads.

## Told::show

```rust
pub fn show(&self) -> f32
```

How much of the look shows. It only keeps the ends of a block clean; a change-over always shows fully, and so does a written effect without a shape, which comes and goes in its own way.

## Told::stands

```rust
fn stands(&mut self)
```

Moves the box of the words, `state.window`, the way `Look.stand` says. It runs right after the story, so everything that reads the box afterwards is already in the right place.

## Told::hazes

```rust
pub fn hazes(&self) -> bool
```

Whether the look darkens or blurs the picture behind its words by itself, in one of the passes of `HAZY`. For every other look with a `stand` the plan adds that pass.

## Told::haze

```rust
pub fn haze(&self) -> [f32; 2]
```

How dark and how soft the picture behind the words is, as the shaders take it: up to `DARKEST` and `SOFTEST`. `stand.dark` and `stand.soft` win over what the story said, and both come and go with the look.

## Told::seen

```rust
pub fn seen(&self) -> [f32; 2]
```

Opacity and brightness of the words, from the free text or from `stand`. The uniforms carry them as `cur.z` (how much is gone) and `cur2.y` (brightness minus 1), so 0 is the usual look; `seen()` in `common.wgsl` applies them.

## HAZE

```rust
const HAZE: f32 = 0.7;
```

How strong a haze is that the look itself does not have, at full `dark`.

## HAZY

```rust
const HAZY: [&str; 3] = ["business", "text", "letters"];
```

The passes that blur and darken the picture behind their words.

## DARKEST

```rust
pub const DARKEST: f32 = 0.85;
```

The darkest a picture gets behind words.

## SOFTEST

```rust
pub const SOFTEST: f32 = 0.03;
```

The widest blur behind words, in picture heights.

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

## spoken

```rust
fn spoken(captions: &[Caption], from: f32, len: f32) -> Vec<Spoken>
```

The words of the captions that overlap the block. A caption without word times shares its time evenly among its words.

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
