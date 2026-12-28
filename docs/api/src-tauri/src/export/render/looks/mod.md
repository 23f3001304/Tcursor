# src-tauri/src/export/render/looks/mod.rs

What the renderer keeps and works out for looks: the list, the clicks, the frame a change-over leaves, the slow follower of the pointer, and the plan of each frame.

## SPOKEN

```rust
pub const SPOKEN: &str = "spoken-words";
```

The look that draws the spoken words itself.

## FOLLOW_MS

```rust
const FOLLOW_MS: f32 = 220.0;
```

The time constant of the slow follower.

## Leaves

```rust
pub struct Leaves { pub start_ms: u32, pub pose: Option<Arc<FramePose>> }
```

The frame a change-over leaves, with the change-over's start. There is no pose when the video starts with one.

## LookState

```rust
pub struct LookState { pub list, pub clicks, pretend, pub stills, apart_ms, rev, held, follow, was, guard }
```

Everything the looks need that lives longer than one frame. `guard` holds every flash of the film (`made/time/flash.md`), worked out again when the looks or the length of the film change.

## Ready

```rust
pub(super) struct Ready { pub plan: Plan, pub on_window: Vec<FxState>, pub stills: Vec<Still> }
```

What one frame needs from the looks, worked out before the graphics card is asked.

## LookState::new

```rust
pub fn new(list: Vec<Look>) -> LookState
```

A state for this list.

## LookState::change

```rust
pub fn change(&mut self, list: Vec<Look>)
```

Takes a new list and counts the change, so held pictures and stills are drawn again.

## LookState::try_on

```rust
pub fn try_on(&mut self, look: Look, click: Option<Click>, all_ms: u32)
```

One look that is not in the project, with a made-up click of its own. A change-over that is tried on leaves another moment, half the film (`all_ms`) away: between two pictures that look the same nobody would see it.

## LookState::jump

```rust
pub fn jump(&mut self)
```

The pointer jumps here, so nothing may glide or smear across.

## LookState::step

```rust
pub(super) fn step(&mut self, at: [f32; 2], view: (Camera, FramePoint), dt_ms: f32) -> [f32; 2]
```

Moves the slow follower toward the pointer (a share of the panel), at the same pace at any frame rate, and remembers the view.

## LookState::was

```rust
pub(super) fn was(&self) -> Option<(Camera, FramePoint)>
```

The view one frame ago.

## LookState::leaves

```rust
pub fn leaves(&self, out_ms: u32, last: Option<&FramePose>, had: Option<Leaves>) -> Option<Leaves>
```

Inside a change-over, the frame it left: the one already held for it, else `last`. The kept pose has no `cut` of its own, so frames do not hold on to each other in a chain.

## FrameRenderer::try_on

```rust
pub(crate) fn try_on(&mut self, look: Look, click_ms: Option<u32>)
```

`LookState::try_on` with the click near the middle of the recording.

## FrameRenderer::place_clicks

```rust
pub(super) fn place_clicks(&mut self, video_start: u64, fps: u64, plan: &[u64], breaks: &[usize])
```

Puts the recorded clicks on the output clock, once per walk of the whole plan. With a made-up click only that one is used. Nothing happens without looks.

## FrameRenderer::spoken_at

```rust
pub(super) fn spoken_at(&self, out_ms: u32) -> bool
```

Whether `spoken-words` is live.

## FrameRenderer::ready

```rust
pub(super) fn ready(&mut self, pose: &FramePose, webcam: bool, before: bool) -> Option<Ready>
```

The plan of this frame with its stills and window effects. `None` without looks or when the plan is empty.

## FrameRenderer::holds

```rust
pub fn holds(&self, cut: &Leaves) -> bool
```

Whether the card still has the picture for this change-over and this list.

## FrameRenderer::hold

```rust
pub fn hold(&mut self, cut: &Leaves, now: &FramePose, shot: Shot) -> anyhow::Result<()>
```

Draws the picture a change-over leaves and keeps it on the graphics card. A video that starts with a change-over starts from the bare wallpaper (`now` with both panels hidden).
