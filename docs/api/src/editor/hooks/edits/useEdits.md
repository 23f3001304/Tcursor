# src/editor/hooks/edits/useEdits.ts

The React wrapper around `makeEdits`.

## useEdits

```ts
export function useEdits(io: EditIo): Edits
```

Builds `makeEdits` once and reads the latest `io` through a ref. The one instance matters: it holds the queue that makes quick repeated adds wait for each other.

### Used by

- `src/editor/hooks/edits/useEditing.ts`.
