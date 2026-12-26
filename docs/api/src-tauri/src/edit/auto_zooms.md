# src-tauri/src/edit/auto_zooms.rs

The zooms the app would add by itself, worked out from the clicks and typing in the recording.

## click_zooms

```rust
pub fn click_zooms(paths: &ProjectPaths, doc: &EditDoc) -> Vec<Zoom>
```

Automatic zooms for a recording, ready for `EditOp::AddZooms`. The document is not changed.

### Inputs

- `paths: &ProjectPaths` - *the project; the clicks come from `events.json` and the typing from `typing.json`.*
- `doc: &EditDoc` - *its own zoom settings decide how strong and how long the zooms are, and its zooms are the ones to keep clear of. `ZoomSettings::enabled` is not read: asking for the zooms is the switch.*

### Returns

`Vec<Zoom>` in time order, on the clock of the document. None of them overlaps another or a zoom already in the document, so asking again after adding them gives an empty list. The ids are the ones `AddZooms` will hand out if the whole list is added to an unchanged document. Empty when the recording has no event log.

### Implementation

1. `autozoom::generate` finds the regions on the event clock.
2. `seed::regions_on_output_clock` moves them to the clock of the document.
3. A region with less than its two ramps (800 ms) left inside the clip is dropped: it could not reach its zoom and come back.
4. `motion::add_zooms` runs on a copy of the document, and the zooms it added are the answer. *Why not filter here:* one rule decides what fits, for the list that is shown and for the op that adds it.

### Used by

- `src-tauri/src/edit/commands.rs` - the `click_zooms` command.
- `src-tauri/src/edit/seed.rs` - `build_default`, when `ZoomSettings::auto_apply` is on.
