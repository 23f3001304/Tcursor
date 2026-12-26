# src/hud/pages/useOpener.ts

Opens a recording in the editor from the recorder, and says so when it cannot.

## useOpener

```ts
export function useOpener(onEdit: ((folder: string) => Promise<void>) | undefined): {
  open: (folder: string) => Promise<void>; browse: () => Promise<void>;
  err: string | null; clearErr: () => void;
}
```

`open` takes a folder. `browse` asks for one with the file dialog first; closing the dialog does nothing. A folder
that was moved or deleted sets `err`.

### Used by

- `src/hud/Hud.tsx`.
