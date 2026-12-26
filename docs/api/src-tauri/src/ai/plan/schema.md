# src-tauri/src/ai/plan/schema.rs

The shape of a request and of its result, and the constants the mapping checks against. No I/O: this is the contract `mapping.rs` fills, `run.rs` returns and `src/shared/aiRun.ts` mirrors on the wire.

## NEW_ID

```rust
pub const NEW_ID: &str = "$new"
```

The id a follow-up op carries where the id of the region the PREVIOUS op created belongs. Rust cannot know it: `AddZoomFull` allocates the id inside `edit::ops::api::apply`, and predicting it here would couple this module to id allocation and be wrong under any concurrent apply (A2). The frontend substitutes the real id by diffing the doc across the apply. For a text that means looking at `doc.texts` too.

## PRE_ROLL_MS

```rust
pub const PRE_ROLL_MS: u32 = 300
```

How far before a click a snapped zoom starts, so the camera is already moving when the click lands rather than reacting to it.

## SNAP_MS

```rust
pub const SNAP_MS: u32 = 1_000
```

A model-supplied time within this of a real click IS that click. Wide enough to absorb the model's own rounding, narrow enough that an unrelated click two seconds away is not claimed as the reason.

## WHY_MAX

```rust
pub const WHY_MAX: usize = 120
```

The sheet gives a reason one line, so a reason gets one line's worth of characters.

## NOTE_MAX

200 characters for the sentence that says what was not done.

## ASK_MAX

500 characters of request. Longer ones are cut before they are sent.

## GLIDE_S

0.1 to 3 seconds for the move into a zoom.

## ASKED_MAX_SCALE

4.0, the editor's own limit, for a zoom the user asked for.

## MIN_SCALE

```rust
pub const MIN_SCALE: f32 = 1.2
```

Below this a zoom is not visible as a zoom, just a drift.

## MAX_SCALE

```rust
pub const MAX_SCALE: f32 = 3.0
```

Above this a recording is visibly soft, so the AI does not go there by itself.

## RENDERABLE_KINDS

```rust
pub const RENDERABLE_KINDS: [ProposalKind; 11]
```

Every kind, all of which the editor can render.

## ProposalKind

```rust
pub enum ProposalKind { Zoom, Layout, Spotlight, Trim, Cut, Speed, Text, Blur, Highlight, Remove, Change }
```

Serialized `snake_case`, the wire name the model answers with and `AiProposalKind` mirrors in TypeScript. `Remove` and `Change` are about something already in the edit.

### name

```rust
pub fn name(self) -> &'static str
```

The wire name, for the schema and the prompt.

### parse

```rust
pub(crate) fn parse(s: &str) -> Option<Self>
```

The wire name back to a kind, trimmed and lowercased, `None` for anything this editor has never heard of. A `None` drops that item alone; the rest of the plan stands.

### needs_asking

```rust
pub fn needs_asking(self) -> bool
```

Text, blur, highlight, remove and change happen only when the user asked for something. A look over the recording must not write words on it or undo the user's work.

## AiAsk

```rust
pub struct AiAsk { pub text: String, pub at_ms: u32, pub selected: Vec<String> }
```

What the user typed, where the playhead is on the document's clock ("here"), and the ids of what is picked ("this"). Only `text` is required. See `Items::of` in `context/items.md` for how ids are written.

## AiProposal

```rust
pub struct AiProposal {
    pub id: String, pub kind: ProposalKind, pub why: String,
    pub at_ms: u32, pub dur_ms: u32,
    pub rect: Option<[f32; 4]>, pub ops: Vec<EditOp>,
}
```

One proposed edit, reviewable on its own.

- `id` - `p0`, `p1`, ... assigned in final order (removals first, then by time), the handle the sheet toggles by.
- `why` - one line, present tense, saying what is happening at that moment. Never what the edit does: the user can see that.
- `at_ms` / `dur_ms` - where it sits on the OUTPUT clock. A trim is `(0, 0)`: it is a property of the clip's ends, not a moment in it.
- `rect` - the region the model named, for the stage outline ONLY. It never reaches `EditDoc`, because `ZoomTarget` is a point and `EffectRegion` has no position at all (A1, A4). `None` when the model named none, or named one this file refused.
- `ops` - what applying it actually does, in order. A SEQUENCE rather than one op because `AddZoomFull` hardcodes `ZoomTarget::Cursor` and there is no add-with-target op, so aiming needs a follow-up `UpdateZoom` carrying `NEW_ID` (A2).

## AiRun

```rust
pub struct AiRun {
    pub model: String, pub vision: bool,
    pub frames: usize, pub elapsed_ms: u64,
    pub proposals: Vec<AiProposal>, pub note: Option<String>,
}
```

One propose pass, and everything the sheet header needs to be honest about it: which model answered, whether it could see, how many frames it ACTUALLY received (not how many were asked for), and how long the wait was. An empty `proposals` is a real answer, not a failure. `note` is one plain sentence on what was not done and why, when there is something to say.

## ClickAt

```rust
pub struct ClickAt { pub t_ms: u32, pub x: f32, pub y: f32 }
```

One click on the OUTPUT clock with its point as 0..1 fractions of the screen content - exactly what `ZoomTarget::Fixed` stores, so a snapped zoom can borrow it without converting anything. Built once per run in `Take::clicks`.
