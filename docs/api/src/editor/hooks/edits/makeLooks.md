# src/editor/hooks/edits/makeLooks.ts

The part of `makeEdits` that is about effects of the catalogue. It is `edits.looks` in the editor.

## LookBase

```ts
export interface LookBase { io: EditIo; blocks; run; inTurn; place }
```

What it borrows from `makeEdits`: applying a change, waiting for the one before, and adding a thing and picking it.

## makeLooks

```ts
export function makeLooks(base: LookBase): LookEdits
```

- `boxAt(ms)`: a box in the middle of what is in view at that moment, smaller when the camera is close.
- `boxed(thing, ms)`: gives a new effect that points something out such a box.
- `boxes(ids)`: the same for effects that a mix has added without one.
- `add(key, { at, rect, like })`: at the playhead or at `at`, for its natural length, on the first free row. A change-over starts exactly where the next piece of film starts when a join is within 1.5 s (`joins.ts`). One that belongs to the whole video is turned on from start to end. A free text begins as the ready text `like`, or as the usual one.
- `addMade(thing, at)`: the same for a ready-made or a kept effect (`readyThing`, `keptThing`) or a graphic, which is not in the catalogue by its own name.
- `mix(key, at)`: all parts of a mix at once, all of them picked.
- `setWhole(id, on)`: for the whole video, or back to a block at its own time and on a free row.
- `swap(ids, key)`: another effect in the same block. A block that had the natural length of the old effect gets that of the new one; a length the person chose stays.
- `swapMade(ids, thing)`: a ready-made or kept effect in the same block (`lookOps.ts`).
- `swapGraphic(ids, key)`: another ready-made graphic in the same block, with the words that were written.
- `reset(ids)`, and `front(id)`, which puts a block on the row above everything it meets.

Any number of effects can be on for the whole video. Adding one that is on already only picks it.

## LookEdits

```ts
export type LookEdits = ReturnType<typeof makeLooks>;
```

### Behaviours

`makeLooks.test.ts`.
