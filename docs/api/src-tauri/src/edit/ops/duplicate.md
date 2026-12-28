# src-tauri/src/edit/ops/duplicate.rs

Copying items on the timeline (`EditOp::Duplicate`): copy, paste and duplicate in the editor all end here.

## CopyAt

```rust
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CopyAt {
    pub id: String,
    pub start_ms: u32,
    #[serde(default)]
    pub layer: Option<u32>,
}
```

One copy to make: which item, where the copy starts, and which row it goes on.

- `id` - *the item to copy. Ids are unique across the document (`ids.md`), so no kind has to be named.*
- `start_ms` - *where the copy starts, on the same clock as every other region.*
- `layer` - *the row, for the kinds that have one (zooms, effects of both kinds, sounds, texts). `None` keeps the row of the original; other kinds ignore it.*

## duplicate

```rust
pub fn duplicate(doc: &mut EditDoc, items: &[CopyAt])
```

Clones a zoom, effect (both kinds), sound, text, caption, layout segment, speed span or camera keyframe per item. The copy has a fresh id, the length of the original and all of its settings.

- Every item is looked up in the document as it was BEFORE the op, so the order of the list never changes what is copied.
- A copy that runs past the clip is cut at its end; one that would start at the end or later is not made. A camera keyframe has no length and is held at the end instead.
- An id nobody has is skipped. Cuts and clips are not copied: two cuts of the same stretch mean nothing, and clips have their own ops.
- A caption's word timings move with it, and words past a shortened end are dropped.
- Captions and camera keyframes are put back in time order. Speed spans and captions may never overlap: `settle.md` makes the older ones give way to the copy. Other kinds may overlap, exactly as when they are dragged.

### Used by

- `src-tauri/src/edit/ops/api.rs` - the `Duplicate` arm of `apply`.
