# src/editor/timeline/add/findThings.ts

Searches the things that can be added.

## findThings

```ts
export function findThings(all: readonly Thing[], query: string): Thing[]
```

Keeps a thing when every word is in its name, or at the start of a word in its hint or search words (so "word" does not find the "password" of Blur). Names that start with the query come first, then other names, then the rest. An empty query keeps all, in their own order.

### Behaviours

`findThings.test.ts`.

### Used by

- `AddBox.tsx`, `src/editor/panels/effects/EffectsPanel.tsx`, `src/editor/ask/box/rows.tsx`.
