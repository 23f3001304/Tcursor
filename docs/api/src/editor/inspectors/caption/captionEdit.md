# src/editor/inspectors/caption/captionEdit.ts

The decisions behind editing a caption. Every one mirrors a rule that Rust's `edit::ops::captions` enforces, so the captions page can only offer an edit the backend will perform - a control that sends a no-op reads as broken. Nothing here mutates a caption: the ops do that, this file only decides what to offer and what to say about it.

## SplitPoint

```ts
export interface SplitPoint { atMs: number; label: string }
```

One place a caption may be cut, and the word that would start the second half. `label` is what goes on the chip.

## insideSpan

```ts
export const insideSpan: (cap: Caption, ms: number) => boolean
```

Strictly between the edges. Rust's `SplitCaption` is a no-op at either edge (the plan pins that: a split exactly at `start_ms` changes nothing), so a Split control offered at one would do nothing.

## splitPoints

```ts
export function splitPoints(cap: Caption): SplitPoint[]
```

Every word boundary this caption can be split at, left to right: each word AFTER the first, cut at that word's own `start_ms`, so the split always lands between words rather than inside one. A boundary outside the caption is dropped (ASR can emit a word whose start precedes its neighbour's), and an instant already offered is never offered twice - both would be Rust no-ops.

A caption with no word timings returns `[]`, and the inspector falls back to "Split at the playhead", which Rust splits at the nearest space in the text instead.

Why word boundaries rather than the playhead in the normal case: a caption cut mid-word reads as a typo in the export, and the ASR words carry the only information about where a cut is safe. Scrubbing to a word boundary by eye on a 2-second pill is not a thing anyone can do.

## nextCaption

```ts
export function nextCaption(caps: Caption[], id: string): Caption | null
```

The caption `merge_captions` would join this one with: the next in TIME order, which is not the next in array order on a doc mid-edit. `null` is exactly the case where Merge must be inert (the last caption), and the inspector disables the button and says why rather than letting a press do nothing.

### Used by

- `src/editor/panels/captions/Lines.tsx` - `insideSpan` and `nextCaption`.

`splitPoints` and `wordsSurvive` have no caller since the caption page took over from the old inspector.
