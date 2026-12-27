# src/editor/panels/graphics/yours/useAddFiles.ts

Adding files to the shelf.

## useAddFiles

```ts
export function useAddFiles(): { busy: boolean; error: string; choose: () => Promise<void>; take: (files: readonly File[]) => Promise<void>; fail: (why: string) => void }
```

`choose` opens the file window and adds what was picked, one after the other. `take` adds files that were dropped, all in one go because a model needs what lies beside it. One file that does not work keeps no other out, and the reason is shown. A folder has no bytes and is refused with advice.

## AddFiles

```ts
export type AddFiles = ReturnType<typeof useAddFiles>
```

What the page hands to the shelf.
