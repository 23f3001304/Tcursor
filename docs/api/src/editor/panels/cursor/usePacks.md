# src/editor/panels/cursor/usePacks.ts

The installed cursor packs and the actions to add one.

## spriteOf

```ts
export const spriteOf: (pack: CursorPackInfo | undefined, kind = "arrow") => string
```

The URL of one picture of a pack, or `""` when the pack has no folder or no such file.

## usePacks

```ts
export function usePacks(onPick: (id: string) => void): { packs, error, busy, add, starter }
```

`add` imports a folder of pictures and picks the new pack. `starter` writes a template folder to fill in and reveals it. A failure sets `error`.
