# src/editor/hooks/doc/useEditorSession.ts

One project's document session: the fetched `EditDoc` and every track that hangs off it (`useEditorData`), the `rev` generation those fetches key on, the serialized op queue, the undo history, the edit clock (`useTimeMap`), the export run and the settings writer. Split out of `Editor.tsx` - the component's own job is view state and composition, and none of the machinery below is view state. It returns one flat object that `Editor` destructures and `buildShellProps` reads whole.

## useEditorSession

```ts
export function useEditorSession(folder: string, quality: number, vidDurMs: number): {
  ...useEditorData(...), docRef, dur, map, outDoc,
  enqueue, record, bumpRev, applyOp, reloadDoc, undo, redo, canUndo, canRedo,
  exportState, saveDocSettings, toast, pushToast, dismissToast,
}
```

`vidDurMs` is `Editor`'s own `<video>`-reported duration: `dur` is that when known, else `doc.trim.out_ms`, and the time map is built from it - which is why it is an input here rather than something the component derives afterwards.

### Behavior

**Time remap.** `useTimeMap(doc, dur)` puts `map` and `outDoc` (the document on the output clock) beside `doc`; nothing else here knows about cuts or speed.

**Preview data.** `useEditorData` fetches what hangs off the document. Camera track and layouts follow `rev`; clicks, thumbnails and the media are fetched per folder (`useEditorData.md`, `useMediaAssets.md`).

**Export state.** `useExportState(pushToast)` holds the export run and listens to its events; `pushToast` shows its warnings (`useExportState.md`).

**`bumpRev()`.** Called after a write has landed, by every path that writes. It tells `useEditorData` which document is in the file now (`markSaved(docRef.current)`) and bumps `rev`. The queue runs one write at a time, so `docRef.current` is the document just written; the `doc` of a later render can already be the next one.

**`notice`.** What went wrong with the edit file and how to try again, or `null`: reading it, making a change, saving a setting, an undo or a redo, or reloading it failed. `StageNotice` draws it.

**`save(d)`.** The one way a whole document is written: settings, undo and redo use it. When it works it clears `notice` and bumps `rev`. When the disk refuses, what is on screen stays, `notice` says that the change was not saved, and Try again writes what is on screen at that moment.

**`docRef`.** A ref mirroring `doc`, set on every render. A closure deferred through `enqueue` reads `docRef.current` when it runs, not the `doc` of the render that made it, because an earlier queued change may not have rendered yet. `applyOp` and `reloadDoc` also write `docRef.current` themselves before they resolve: the next queued task runs before React renders, and an undo would otherwise push the old document onto the redo stack.

**`applyOp(op)`.** Queued. Records an undo step, sends one edit op with `applyEditOp`, takes the returned document and bumps `rev`, except for ops on effects, mixes, objects and added sounds (`DRAWN_ONLY`), which change nothing that is fetched here, so the preview updates at once. Those only tell the mix of the added sounds that the document was saved. When it fails, `notice` offers the same change again and `unrecord` takes the undo step back.

**`reloadDoc()`.** For changes the backend writes to `edit.json` itself (transcription). Queued: reads the file, records one undo step, takes the document and bumps `rev`. A failed read changes nothing and offers a retry.

**`enqueue`.** One `createQueue()` for the editor's lifetime, shared by `applyOp`, `reloadDoc`, settings saves, undo, redo and keeping the AI's suggestions (`usePlan`).

**`saveDocSettings`.** From `useDocSettings.ts`: records an undo step and saves a patched `settings` object, in the same queue.

**Toast.** `useUndoToast` gives `toast`, `pushToast` and `dismissToast`; its `onSwap` fires once per undo or redo.

### Used by

`Editor` (`src/editor/Editor.tsx`) - the sole caller.

### Behaviors

`useEditorSession.test.tsx`, with the backend replaced by one document in memory:

- `says so instead of opening forever, and opens on another try`
- `says that a change was not saved, and makes the same change on another try`
- `says that a setting was not saved, and saves what is on screen on another try`
- `says so when an undo could not be saved`
- `keeps the undo steps as they are when a reload fails`
- `is asked for once when a recording opens` (the preview's sound)
- `is mixed again once a volume is saved, and the waveforms stay`
- `follows the last of two saves in a row, and the waveforms follow the offset`
- `is left alone by a change that has nothing to do with it`
