# src/editor/hooks/doc/useDocSettings.ts

Saves a change of the project's settings (background, cursor, camera, captions, sound). Changes to blocks on the timeline go through `applyOp` instead (`useEditorSession.md`).

## useDocSettings

```ts
export function useDocSettings(
  docRef: RefObject<EditDoc | null>,
  setDoc: (d: EditDoc) => void,
  record: (current: EditDoc) => RecordToken,
  save: (d: EditDoc) => Promise<void>,
  enqueue: <T>(fn: () => Promise<T>) => Promise<T>,
): { saveDocSettings: (nextSettings: EditDoc["settings"]) => Promise<void> }
```

`saveDocSettings` waits for its turn in the editor's one queue, records an undo step, shows the new document at once and then writes it to disk with `save`, which also tells the person when the write fails (`useEditorSession.md`).

The document is read from `docRef` when the task runs, not when it is called. A save can wait behind an `applyOp` that is still on its way; with the document of the call, the save would put the state from before that edit back, on screen and on disk. For the same reason the task writes `docRef.current` itself: the next task in the queue runs before React renders again.

### Used by

`useEditorSession.ts`.

### Behaviours

`useDocSettings.test.ts` pins the order of a settings save behind an edit that is still running. What happens when the disk refuses is tested in `useEditorSession.test.tsx`.
