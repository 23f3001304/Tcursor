# src-tauri/src/ai/plan/ops/alter.rs

What is already in the edit, removed or made different. Only ever by handle, and only for items that exist.

## each

```rust
pub(crate) fn each(e: RawEdit, items: &Items) -> Vec<RawEdit>
```

`remove_all` and `change_all` written out as one plain item for every match: the kind in `what` (or `everything`), starting from `after` up to but not at `before`. A `before` of 0 means no end. Any other item passes through as it is.

*Why it exists:* small models cannot be trusted to compare times. Asked to remove the zooms after ten seconds, a 12B model listed all four and wrote "it starts at 4.0, which is before 10" next to the first. They do reliably turn "after ten seconds" into a stretch, so the comparing is done here. It also keeps an answer about sixty zooms one line long.

## target

The item a handle stands for.

## remove

The remove op for the item, with the item's own span, so the UI can point at what would go.

## change

```rust
pub(crate) fn change(e: &RawEdit, r: &Reading) -> Option<Found>
```

One update op with only what is different. Values that kind of item does not have (`changeable`) are ignored. An item the same answer removes is left alone. The op is tried on a copy of the document, and one that changes nothing is dropped, since small models like to repeat every value they were shown.

The span of the result is where the item will be.

## moved

```rust
fn moved(e: &RawEdit, item: &Item, r: &Reading) -> Option<(u32, u32)>
```

The item's new times, or `None` to stay. A time within `SAME_MS` of the present one is the transcript's rounding coming back, not a request. Only a start that lies after the item's end moves the whole block and keeps its length. On a row where blocks may not overlap it stops at its neighbours.

## glide

```rust
fn glide(e: &RawEdit, item: &Item, doc: &EditDoc) -> Option<(u32, u32)>
```

"Slower" and "faster" for a zoom. The model gives the seconds the camera takes to move in; the way out keeps its proportion to the way in. Held to `GLIDE_S`.

## strength

The new strength, or `None` when it is the one the model was shown.

## SAME_MS

60, just over the rounding of times printed with one decimal.
