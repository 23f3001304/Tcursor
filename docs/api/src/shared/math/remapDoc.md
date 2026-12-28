# src/shared/math/remapDoc.ts

TS mirror of Rust `edit::remap_doc` (`docs/api/src-tauri/src/edit/remap_doc.md`).

## outSpans

```ts
export function outSpans(m: TimeMap, start: number, end: number): [number, number][]
```

Where the source from `start` to `end` plays in the output: one span per piece, in output order. Pieces that touch join into one, so without moved clips there is at most one span, from `outOf(start)` to `outOf(end)`. A port of Rust `TimeMap::out_spans`.

- `lands in one piece between its two ends while no clip has moved`
- `shows wherever its moments play when a clip has moved`

## wordsIn

```ts
function wordsIn(map: TimeMap, c: Caption, piece: [number, number], only: boolean): Caption["words"]
```

A caption's words for one of its pieces, a port of Rust `words_in`. Every word stays in the list, because a word's place in it is its place in the caption's text. One that is not heard in this piece takes no time and shares the start of the next word heard, or the end of the piece when none follows. `only` is true for a caption that is still in one piece, where each word takes its first span as it is.

## remapDoc

```ts
export function remapDoc(doc: EditDoc, map: TimeMap): EditDoc
```

A copy of `doc` on the output clock. `zooms`, `layout`, `effects`, `texts` and `captions` go through `outSpans`: a block becomes one block per piece, each with the id and the fades of the original, and one that lies inside a cut is dropped. `camera_moves` map `t_ms` through `outOf`. `looks` go through `outSpans` too, but pieces that touch become one block again, so a cut inside an effect does not play its entrance twice; one for the whole video runs over all of the output. `trim`, `cuts`, `clips` and `speed` are cleared because the map has consumed them, and `sounds` because they are mixed by the engine and not drawn, and `clip_ms` becomes `outDurMs(map)`.

A block used to go from `outOf(start)` to `outOf(end)` in one piece. With clips in another order that is not where its moments play: a block that ended at a join vanished, and one across a join ran over the wrong clip.

Because pieces share an id, a reader that looks a block up by id here must say which piece it wants (`pickedMask` in `stage/mask/useStageMask.md`).

Recomputed once per doc change by `useTimeMap`, never per tick; the timeline keeps the original doc (clip time), the stage gets this one (output time).

`remapPieces.test.ts` ports the cases with moved clips from `remap_doc_tests.rs` and `remap_spans_tests.rs`; `remapDoc.test.ts` holds the rest.
