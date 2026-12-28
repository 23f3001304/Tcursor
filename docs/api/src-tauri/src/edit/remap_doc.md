# src-tauri/src/edit/remap_doc.rs

Every region list of an `EditDoc` moved onto the OUTPUT clock through a `TimeMap` (`export/remap.md`), so the renderer and the preview evaluate zooms, layouts, effects and camera moves in the time the viewer sees. `render_edit::EditState::of` runs the doc through this before `fromedit` builds any track, which is why no evaluator changed for the time remap. Mirrored by `src/shared/math/remapDoc.ts` (`docs/api/src/shared/math/remapDoc.md`).

## remap_doc

```rust
pub fn remap_doc(doc: &EditDoc, map: &TimeMap) -> EditDoc
```

A clone of `doc` with: `zooms`, `layout`, `effects`, `texts` and `captions` mapped through `map.out_spans` (`export/remap_spans.md`): a block shows wherever its moments play. That is one piece as long as the clips are in their recorded order, no piece when all of it is cut out, and several pieces when the clips it lies on were moved apart; `looks` mapped the same way, except that pieces which touch become one block again (a cut inside a look would otherwise play its entrance twice) and a look for the whole video covers all of the output; `camera_moves` mapped `t_ms` (a keyframe pinned to a removed moment lands on the cut's end, the frame the viewer sees next); every duration (`zoom_in_ms`, `zoom_out_ms`, `transition_ms`, `transition_out_ms`, `fade_in_ms`, `fade_out_ms`, `in_ms`, `out_ms`) untouched, which is the whole point of approach A in the design (a 350 ms zoom-in stays 350 ms of output inside a 2x span, and a text's 420 ms pop stays 420 ms of output too); ids untouched; `trim` reset, `cuts`, `clips` and `speed` emptied (consumed - `clips` joins the cleared fields here; a later task teaches `TimeMap::build` to read it instead), `clip_ms` set to `map.out_dur_ms()`; `sounds` emptied, because `sound::film` lays them on the clock of the film by itself, each by its strongest moment; `settings` and `aspect` as they were.

Captions carry one thing the other lists do not: each caption's `words` have their OWN timings, and `words_in` maps them too. Without that the line would move but the word-by-word highlight would drift off the syllable inside a speed span.

## looks_on

```rust
fn looks_on(map: &TimeMap, looks: &[Look], edges: &[Edge]) -> Vec<Look>
```

The effects on the clock of the finished video. Pieces that touch stay one block, or a cut inside of it would play its entrance twice. One that ends on the edge of a scene is fitted to it (`scene::Edge::fit`).

## words_in

```rust
fn words_in(map: &TimeMap, c: &Caption, piece: (u32, u32), only: bool) -> Vec<CaptionWord>
```

The words of a caption for one of its pieces. The list always keeps every word, because the highlight finds a word in the caption's text by its place in the list. A word that is cut out, or that belongs to another piece, gets no length and the start of the next word that is heard.

### Behaviours

- `regions_move_to_the_output_clock_and_keep_their_durations` - a zoom at clip 2200..3200 on the parity fixture lands at 700..1350 with its 350/450 ms ramps intact.
- `a_region_entirely_inside_a_cut_is_dropped_and_one_straddling_it_shrinks`.
- `texts_move_to_the_output_clock_and_clips_are_consumed` - two texts at clip 2200..3200 and 1100..1900 on the parity fixture: the first lands at 700..1350 with its `in_ms`/`out_ms` untouched, the second (entirely inside the fixture's cut) is dropped; a `Clip` in `doc.clips` is gone from the result.
- `camera_moves_map_their_time_and_the_consumed_fields_are_cleared`.
- `a_plain_map_is_the_identity_on_regions`.
- `a_block_stays_on_its_own_moments_when_the_clips_change_places` - a zoom over a moved clip follows it, and one across a join of clips that were moved apart shows in both places.
- `a_word_cut_out_of_a_caption_leaves_the_others_lined_up_with_the_text`.
