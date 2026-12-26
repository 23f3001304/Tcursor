# src/editor/timeline/add/findThings.ts

Searches the things that can be added.

## findThings

```ts
export function findThings(all: readonly Thing[], query: string): Thing[]
```

Keeps a thing when every word is in its name, hint or search words. An empty query keeps all.
