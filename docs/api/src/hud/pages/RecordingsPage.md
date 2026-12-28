# src/hud/pages/RecordingsPage.tsx

The recordings made or opened lately, each with a picture, when it was made and how long it is.

## RecordingsPage

```ts
export function RecordingsPage({ opener }: { opener: Opener }): JSX.Element
```

- The list is `list_recent_projects`, read when the page opens. A picture that is missing or does not load becomes a
  film icon.
- Pressing one opens it. While it opens, the list and both buttons are disabled, so nothing opens twice.
- "New film" begins one without a recording.
- "Open another…" is the file dialog, for a project that is not in the list.

### Used by

- `src/hud/Hud.tsx`.
