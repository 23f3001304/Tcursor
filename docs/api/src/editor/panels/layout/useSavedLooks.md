# src/editor/panels/layout/useSavedLooks.ts

Reads and writes the saved looks in the app's settings.

## useSavedLooks

```ts
export function useSavedLooks(): { looks, start, write }
```

Built on `useAppSettings`. These live in the app's settings, not in the project, so every video sees them.

- `looks` - the saved presets.
- `start` - the appearance new recordings start with, or `null` before the first read.
- `write(change)` - reads the settings fresh, applies `change` and saves them whole. *Why fresh:* the settings may have been changed elsewhere since the list was opened. Writes run one after another, so a second one does not undo the first.

Tests: `useSavedLooks.test.tsx`.
