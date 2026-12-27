# src/editor/hooks/edits/useEditing.ts

Gathers everything that changes the video: edits, automatic jobs, captions, the AI plan and the ask field.

## useEditing

```ts
export function useEditing(a: {
  folder: string; session: ReturnType<typeof useEditorSession>; picks: Picks;
  time: TimeStore; onSeek: (ms: number) => void;
}): Editing
```

- The edits get the camera's view at a moment (`camAt` on the output clock), so a new effect's box starts on what is shown. The plan gets the toast as `say`.
- The playhead is not moved for a new thing while the video plays.
- `quiet` is the silent spans with time around clicks kept and already cut parts removed.
- After AI changes, the timeline zooms in on a small group (one row, few blocks, under 90 seconds). Otherwise it goes to the start of the changes. Then it sweeps.
- `running` is true while the AI works or has suggestions waiting.

## Editing

```ts
export type Editing = ReturnType<typeof useEditing>
```

### Used by

- `src/editor/Editor.tsx`, `src/editor/hooks/input/keyJobs.ts`, `src/editor/model/shellProps.ts`.
