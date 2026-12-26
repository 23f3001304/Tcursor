# src-tauri/src/export/cursor/path_segment.rs

How a recorded cursor route is cut into rests and moves, split out of `path.rs` (`path.md` says what the split is for). A private module of `path`: `Pt` is one frame-local sample, `Seg` one rest or move over samples `i0..=i1`, timed `[t0, t1]`.

## REST_MS

```rust
pub const REST_MS: u32 = 120;
```

How long the hand must hold still (within `rest_px`) for a pause to count as a rest. Measured to the first sample that LEFT the spot, so a silent gap - a mouse at rest emits no events - is a rest too. Shorter hesitations mid-move are part of the move (and are what Smoothness irons out).

## anchors

```rust
pub(super) fn anchors(events: &[&MouseEvent]) -> Vec<Option<usize>>
```

Per sample, `Some(last)` on a button press: the index of that button's release, up to which the cursor must be the recording verbatim. A press whose release was never recorded anchors only itself.

## segment

```rust
pub(super) fn segment(pts: &[Pt], until: &[Option<usize>], r: f32) -> Vec<Seg>
```

The rest scan. From each sample, extend a run while the samples stay within `r` px of the run's FIRST sample; the run is a rest when it lasts `REST_MS` (measured to the first sample that left, so a gap counts) OR holds a click (however short - a click mid-flight is still an exact anchor). From a press the run goes on to its release however far the hand travels, so a drag is one rest and is played back raw. Moves fill the space between rests: from the previous rest's last sample to this rest's first, starting `move_start` before the first sample that left. A rest's `t1` is patched to the following move's `t0` once known. A recording with no rest at all is one move.

## move_start

```rust
fn move_start(pts: &[Pt], pb: usize) -> u32
```

When a move leaves the rest whose last sample is `pb`: `LEAD_MS` (16 ms) before the first sample that left, or the whole gap if shorter. The first vertex of a move is timed here, so a departure from a long silence is a short lead-in rather than a jump.
