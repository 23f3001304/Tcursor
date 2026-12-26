# src/editor/hooks/edits/makeEdits.ts

Every way the editor changes the timeline by hand (add, remove, copy, split, drag, reorder), built over one `EditIo`: how to apply an op, read the document, the playhead and the picks, and show something. No React, so the tests drive it with a plain object.

## makeEdits

```ts
export function makeEdits(io: EditIo): Edits
```

**`addRun(op, more)`** applies `op`, picks what it made, runs the ops of `more.after` on it, and scrolls it into view. What an op made is what the document did not hold before (`newIds`).

A `set_speed` inside an older speed part makes two: the new part, and the rest of the older one behind it, which needs an id of its own. Only the first, the part that was asked for, is picked. Picking both made the next change of speed set the older part too.

- `picks the new speed and not the rest of the older one it was put into`
