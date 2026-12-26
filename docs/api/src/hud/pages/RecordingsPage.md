# src/hud/pages/RecordingsPage.tsx

The recordings made or opened lately, each with a picture, when it was made and how long it is.

## RecordingsPage

```ts
export function RecordingsPage({ onOpen, onBrowse }: {
  onOpen: (folder: string) => Promise<void>; onBrowse: () => Promise<void>;
}): JSX.Element
```

- The list is `list_recent_projects`, read when the page opens. A picture that is missing or does not load becomes a
  film icon.
- Pressing one opens it. While it opens, the list and "Open another…" are disabled, so nothing opens twice.
- "Open another…" is the file dialog, for a project that is not in the list.

### Used by

- `src/hud/Hud.tsx`.
