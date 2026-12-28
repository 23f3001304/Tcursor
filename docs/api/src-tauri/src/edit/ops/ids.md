# src-tauri/src/edit/ops/ids.rs

The next free id for each region list, moved out of `edit/ops/api.rs` verbatim for headroom (2026-09-15, M5 plan ADDED-7). Each is the highest numeric suffix on the list's own prefix plus one, else the list's length, so an id is never reused after a delete-then-add. `pub(crate)`: only the ops call them.

## next_zoom_id

```rust
pub(crate) fn next_zoom_id(doc: &EditDoc) -> String
```

`"z<n>"` for `doc.zooms`.

## next_layout_id

```rust
pub(crate) fn next_layout_id(doc: &EditDoc) -> String
```

`"l<n>"` for `doc.layout`.

## next_cam_id

```rust
pub(crate) fn next_cam_id(doc: &EditDoc) -> String
```

`"k<n>"` for `doc.camera_moves`.

## next_caption_id

```rust
pub(crate) fn next_caption_id(doc: &EditDoc) -> String
```

`"cap<n>"` for `doc.captions`. The same prefix `asr::group::group_words` stamps on a freshly transcribed track, deliberately: a Split made after a transcription then keeps counting from where the track left off (`cap12` after `cap0..cap11`) instead of minting a `cap0` that already exists. The highest-suffix-plus-one rule is what makes that safe - it reads the ids that are actually there, not a counter.

Captions used to share `c<n>` with cuts. The editor selects by id alone, so a caption `c0` opened the cut `c0`.

## next_look_id

```rust
pub(crate) fn next_look_id(doc: &EditDoc) -> String
```

`"look<n>"` for `doc.looks`.

## separate_caption_ids

```rust
pub(crate) fn separate_caption_ids(doc: &mut EditDoc)
```

Gives a new id to every caption whose id is already taken by another item or by an earlier caption; everything else stays as it is. This is what repairs a project saved while captions and cuts shared a prefix: `EditDoc::load` calls it, so no schema version is needed, and the same file always gets the same names. A caption that still holds a `c<n>` id nobody else has keeps it.

### Behaviors

- `every_kind_of_item_has_a_prefix_of_its_own` - z, l, k, cap, t, cl, e, c, s.
- `a_saved_caption_that_shares_an_id_is_renamed_and_nothing_else_changes`, `removing_or_updating_a_cut_or_a_caption_touches_only_that_one`, `a_new_cut_steps_past_captions_that_still_hold_cut_like_ids`, `captions_made_by_adding_splitting_or_replacing_never_share_an_id`.

## next_text_id

```rust
pub(crate) fn next_text_id(doc: &EditDoc) -> String
```

`"t<n>"` for `doc.texts`.

## next_sound_id

```rust
pub(crate) fn next_sound_id(doc: &EditDoc) -> String
```

`"snd<n>"` for `doc.sounds`.

## next_clip_id

```rust
pub(crate) fn next_clip_id(doc: &EditDoc) -> String
```

`"cl<n>"` for `doc.clips`. The prefix is `cl`, not `c` - `c` belongs to `next_cut_id` (`timeops.rs`), and a shared prefix would hand out an id that `next_clip_id`'s own highest-suffix scan would never see, since it only ever looks at `doc.clips`.

### Used by

- `src-tauri/src/edit/ops/api.rs` - the `AddLayoutSeg` / `AddCameraMove` arms.
- `src-tauri/src/edit/ops/motion.rs` - `add_zoom` (the shared `AddZoom` / `AddZoomFull` body).
- `src-tauri/src/edit/ops/captions.rs` - `apply_caption`'s `SplitCaption` arm.
- `src-tauri/src/edit/ops/textops.rs` - `apply_text`'s `AddText` arm.
- `src-tauri/src/edit/ops/clipops.rs` - `split`'s no-clips-yet branch (two new ids) and its splitting-an-existing-clip branch (one new id).
