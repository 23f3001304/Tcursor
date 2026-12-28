# src/editor/hooks/doc/useLostEdits.ts

Says once that the edits of a project could not be read. The backend moves such a file aside and opens the recording with new edits (`src-tauri/src/edit/lost.rs`); without this card the work would just be gone from the screen.

## LOST

```ts
const LOST: Omit<Notice, "onRetry">
```

The words of the card: the recording is fine, and the old edits are kept as `edit.json.corrupt`. Its button says "Continue".

## useLostEdits

```ts
export function useLostEdits(folder: string, opened: boolean, setNotice: (n: Notice | null) => void): void
```

Asks `editLost(folder)` as soon as the document is there (`opened`), because the backend only knows after it has read the file. The button takes the card away. Used by `useEditorData`; tested in `useLostEdits.test.tsx`.
