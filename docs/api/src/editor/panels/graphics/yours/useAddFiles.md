# src/editor/panels/graphics/yours/useAddFiles.ts

Adding files to the shelf.

## useAddFiles

```ts
export function useAddFiles(): { busy: boolean; error: string; choose: () => Promise<void>; fail: (why: string) => void }
```

Opens the file window and adds what was picked, one after the other. One file that does not work keeps no other out, and the reason is shown.
