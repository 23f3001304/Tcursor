# src/editor/panels/graphics/yours/useFileDrop.ts

Taking files from the desktop.

## useFileDrop

```ts
export function useFileDrop(take: (files: File[]) => void): { over: boolean; bind: object }
```

Handlers for an area that takes files, and whether some are held above it. What is not a file, such as a card on its way to the timeline, is left alone.

### Behaviours

- `takes files from the desktop, and says why one was left out`
