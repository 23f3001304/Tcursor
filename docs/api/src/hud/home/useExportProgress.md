# src/hud/home/useExportProgress.ts

The recorder's side of an export that runs while the editor is closed: how far it is, and what went wrong.

## useExportProgress

```ts
export function useExportProgress(lastFolderRef: RefObject<string>): {
  exporting: boolean; pct: number; exportErr: string | null; clearExportErr: () => void;
}
```

- `export-progress` sets `exporting` and `pct`, and clears an older error.
- `export-done` carries the file's own path; the file is shown in Explorer.
- `export-cancelled` gives the Record button back.
- `export-error` keeps the message for the note, and shows the raw `video.mp4` of the last take when its folder is
  known (`lastFolderRef`).

### Used by

- `src/hud/Hud.tsx`.
