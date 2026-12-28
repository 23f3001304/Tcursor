# src/editor/hooks/edits/makeEdits.ts

Every way the editor changes the timeline by hand (add, remove, copy, split, drag, reorder), built over one `EditIo`: how to apply an op, read the document, the playhead and the picks, and show something. No React, so the tests drive it with a plain object.

## makeEdits

```ts
export function makeEdits(io: EditIo): Edits
```

**`addRun(op, more)`** applies `op`, picks what it made, runs the ops of `more.after` on it, and scrolls it into view. What an op made is what the document did not hold before (`newIds`).

A `set_speed` inside an older speed part makes two: the new part, and the rest of the older one behind it, which needs an id of its own. Only the first, the part that was asked for, is picked. Picking both made the next change of speed set the older part too.

It is also what turns an old text into a free one (`text_to_free`), since that makes a block with a new id.

**`looks`** is everything about the effects of the catalogue (`makeLooks.ts`). `add` passes effects, ready-made and kept ones and mixes on to it, so cards, menus, the ask field and a drop on the timeline all call `add`. A ready-made graphic is dressed in the style that was chosen last (`dressed`).

**Music.** A film has one music at a time. New music takes the free stretch it is put into and goes with the whole video when that is all of it. On top of music that is there it only changes the style of that one. `placeMusic.test.ts` covers this.

**`io.view(ms)`** is the camera at that moment. A new effect that points something out gets its box from it.

- `picks the new speed and not the rest of the older one it was put into`
