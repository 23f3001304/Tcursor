# src-tauri/src/ai/plan/mapping.rs

The model's answer read and checked, and the only place that decides what the director may suggest. Every proposal becomes `EditOp`s that already exist. How each kind does is in `plan/ops/`; this file reads the answer, orders the result and holds the checks they share.

The governing rule is that a bad item costs its siblings nothing: each one is parsed and checked by itself, and what does not hold up is dropped alone.

## Reading

```rust
pub struct Reading<'a> { pub dur_ms, pub clicks, pub doc, pub items, pub asked, pub sees, pub gone }
```

What an answer is checked against. `sees` is whether pictures went along. `gone` is filled by `read_plan`: the handles this same answer removes, whose space is therefore free.

## Reading::rect

```rust
pub(crate) fn rect(&self, rect: Option<[f32; 4]>, from: u32, to: u32) -> Option<[f32; 4]>
```

A box from the answer, or `None` when it cannot be trusted: not a proper box (`sane_rect`), or from a model that saw no picture and either with no click in it around that time or larger than half the frame. Such a model likes to answer with a box around everything, which holds every click and says nothing. A blur over the wrong spot is worse than none, because the user believes something is hidden.

## Plan

```rust
pub struct Plan { pub proposals: Vec<AiProposal>, pub note: Option<String> }
```

## read_plan

```rust
pub fn read_plan(raw: &str, reading: &Reading) -> Option<Plan>
```

`None` when there is no plan in the answer at all.

### Implementation

1. `extract_json`, then every element on its own as a `RawEdit`. One with a string where a number belongs is dropped and the others stay.
2. `alter::each` writes `remove_all` and `change_all` out as single items.
3. Unknown kinds go, and so do kinds that need asking when nobody asked.
4. Each item through `add`, `alter::remove` or `alter::change`.
5. Order: removals first, then by time. A new block may take the space of a removed one, and that space is free only once the removal has run.
6. `space::drop_overlaps`, then ids `p0`, `p1`, ... in that order.

The note is the model's own, cut to `NOTE_MAX`. When it did answer with edits and none of them held up, the note says that instead, so an empty list is never unexplained.

## RawPlan

The answer's outer object. The elements stay untyped on purpose, see step 1. `plan`, which the model writes for itself, is not read.

## RawEdit

Every value any kind uses, all optional, times in seconds. One struct rather than one per kind, so an extra or a missing key never costs the item.

## proposal

A `Found` with the kind and the reason. Its id comes later.

## ms

Seconds as milliseconds, or `None` when negative or not a time.

## finite

A number that can be used as one.

## words

Text for the picture: spaces tidied, empty lines gone, line breaks kept, at most `MAX_TEXT_CHARS`. `None` when nothing is left.

## sane_rect

```rust
pub(crate) fn sane_rect(r: &[f32; 4]) -> bool
```

All four finite, `w > 0.02`, `h > 0.02`, and inside `[0, 1]` with a 0.001 tolerance for a model that rounds. A box smaller than 2% of the frame is a point, not a region.

## tidy

```rust
fn tidy(line: &str, max: usize) -> String
```

Whitespace collapsed, then cut at a word boundary to `max`. A single longer word is cut hard rather than returning nothing.
