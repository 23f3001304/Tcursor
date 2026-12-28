# src/hud/pages/useOpener.ts

Opens a recording in the editor from the recorder, or a new film without one, and says so when it cannot.

## useOpener

```ts
export function useOpener(onEdit: ((folder: string) => Promise<void>) | undefined): {
  open: (folder: string) => Promise<void>; browse: () => Promise<void>; begin: () => Promise<void>;
  err: string | null; clearErr: () => void;
}
```

`open` takes a folder. `browse` asks for one with the file dialog first; closing the dialog does nothing. `begin` makes a new film (`newFilm`) and opens it. A folder
that was moved or deleted sets `err`.

### Used by

- `src/hud/Hud.tsx`.

## Opener

```ts
export type Opener = Pick<ReturnType<typeof useOpener>, "open" | "browse" | "begin">;
```

The three ways into the editor, as the Recordings page takes them.
