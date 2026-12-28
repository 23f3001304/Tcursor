# src-tauri/src/edit/ops/settle.rs

Puts the lists that may not overlap (cuts, speed parts, captions) back in order after an edit. The ops themselves only write the positions they were asked for; `api::apply` and `edit::commands::apply_and_refit` take a `Before` first and settle once at the end. Zooms, effects, titles, layouts and camera keyframes may overlap and are never touched here.

**Why once, at the end.** Moving three captions together arrives as one batch of three updates. Settling after each one would trim the first against the second, which is about to move out of the way.

## Before

```rust
pub(crate) struct Before { cuts: Vec<Cut>, speed: Vec<Speed>, captions: Vec<Caption> }
```

The three lists as they were before the edit. An item whose id, start or end differs from its entry here is one the user just edited; every other item is an older neighbour.

## Before::of

```rust
pub(crate) fn of(doc: &EditDoc) -> Self
```

Copies the three lists.

## Before::settle

```rust
pub(crate) fn settle(self, doc: &mut EditDoc)
```

Settles each list that changed, and leaves an unchanged one alone, so an unrelated edit never rewrites it:

- cuts: `timeops::normalize_cuts` (overlapping cuts merge).
- speed: `settle_speed`.
- captions: `settle_captions`.
- what was said gets the end its own length has in the film (`speech::settle`), and then every moment of a drawing that waits for a word is set (`cues::settle`).

## uncovered

```rust
fn uncovered(span: Span, taken: &[Speed]) -> Vec<Span>
```

What is left of `span` once every part in `taken` is taken out of it, in time order.

## settle_speed

```rust
fn settle_speed(doc: &mut EditDoc, was: &[Speed])
```

The part just added, moved or stretched wins where parts overlap, the newest first. An older part keeps what is left of it on either side: its first piece keeps the id, a second piece gets a new one (`next_speed_id`). An older part that is covered completely goes away. Everything is clamped to the clip and the factor to `FACTOR_MIN..FACTOR_MAX`; an empty part is dropped.

## settle_captions

```rust
fn settle_captions(doc: &mut EditDoc, was: &[Caption])
```

Calls `make_room` for each caption that was added or whose time changed. If there is no room, a moved caption goes back to its old time (with its old word times) and a new one is not added. Ends with `separate`.

## make_room

```rust
fn make_room(caps: &mut [Caption], id: &str) -> bool
```

The caption `id` keeps the time it was given and its neighbours stop at its edges: one that starts earlier ends where it begins, one that starts later begins where it ends. A neighbour always keeps `MIN_CAPTION_MS` (or its own length if that is shorter), so none disappears; the edited caption stops there instead. `false`, with nothing changed, when that leaves less than `MIN_CAPTION_MS` for the edited one.

## separate

```rust
pub(crate) fn separate(caps: &mut [Caption])
```

Sorts captions by time and removes any overlap that is left, for lists that arrive whole (`SetCaptions`): each caption ends where the next one begins, and two that start together share the time.

### Behaviors

- `settle_tests.rs` - speed: a new part inside, across and over older ones; a moved part; two parts moved in one batch; cuts merged once per batch; ids.
- `settle_captions_tests.rs` - captions: moved onto a neighbour, stretched over one, no room, moved as a group, `SetCaptions` with overlaps.
