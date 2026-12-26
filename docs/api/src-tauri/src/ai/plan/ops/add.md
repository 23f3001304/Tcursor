# src-tauri/src/ai/plan/ops/add.rs

New things: one item of the model's answer checked and mapped onto the ops that make it. Anything that does not hold up drops that one item and never the rest.

## Found

```rust
pub(crate) struct Found { pub from: u32, pub to: u32, pub rect: Option<[f32; 4]>, pub ops: Vec<EditOp> }
```

What an item came down to: its span, the box to outline on the stage, and the ops in order. A follow-up op carries `NEW_ID`.

## Found::new

A `Found` without a box.

## add

```rust
pub(crate) fn add(e: &RawEdit, kind: ProposalKind, r: &Reading) -> Vec<Found>
```

The item as zero or more findings. More than one only for a cut or a speed that has to go around something: each free piece is its own proposal, so the whole stretch the user asked for is covered and nothing overlaps.

## min_ms

The shortest block worth having, per kind: 600 ms for a zoom or a spotlight, 1000 for a layout or a speed, 300 for the rest.

## span

```rust
fn span(kind: ProposalKind, e: &RawEdit, r: &Reading) -> Option<(u32, u32)>
```

The item's times in ms. Refused when they start outside the clip, run backwards, or end more than `PAST_END_MS` past the end; a smaller overrun is the model's rounding and is brought back. Then held to the kind's shortest and longest length. The longest (6 s for a zoom, a spotlight and a highlight) applies only when nobody asked: "zoom in from 10 to 30" means 20 seconds.

## gaps

The free pieces of a span on a kind's row that are long enough to keep.

## zoom

`AddZoomFull`, then `UpdateZoom { target: Fixed }` when there is a point to aim at.

- The time: a zoom near a click starts `PRE_ROLL_MS` before it. Near is a second when the AI looks over the recording by itself, and only 0.3 s when the user asked, since then the time is likely one they named.
- The scale: the model's own, else from how much of the frame the box covers, else 2.
- The point: the middle of the box, else the click, else the zoom follows the pointer. A box around the whole frame (`WHOLE_FRAME`) is no box: its middle is the middle of the screen, not what the user means.
- It shrinks to the longest free piece, or goes.

## snap_to_click

The nearest click within `SNAP_MS`, or `None`.

## layout

`AddLayoutSeg`, for the three layouts that show the webcam large. A switch back to the plain screen is where the recording already is.

## factor

A usable speed: finite, above 0, more than 1% away from 1, and held to the remap's own range.

## speed

`SetSpeed` for each free piece.

## wire

A name from the answer as the editor's own enum, or `None` when there is no such name.

## text

`AddText`, then `UpdateText` with the words, and the place and size when the model gave them; otherwise the style's own stay. `sub` is always set, because a new lower third comes with a sample second line that must not reach the video. Nothing without words.

## blur_strength

0 to 100 as a place inside `STRENGTH_RANGE`.

## dim

0 to 100 as how dark the rest gets, held to the 20 to 90 the inspector offers.

## effect

`AddEffect`, then `UpdateEffect`. All three kinds need a box. A blur and a highlight carry it. A spotlight has no place of its own (it follows the pointer), so its box only sets the radius.

## trim

`SetTrim`. An end at or near the clip's end is written as 0, "to the true end". Keeping everything is no decision and gives nothing. The proposal sits at 0 with no length, since a trim is about the clip's ends.

## PAST_END_MS

1000.

## WHOLE_FRAME

0.95 of the frame on both sides.
