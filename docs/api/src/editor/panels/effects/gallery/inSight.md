# src/editor/panels/effects/gallery/inSight.ts

Tells when an element scrolls into and out of sight.

## inSight

```ts
export function inSight(el: Element, call: (seen: boolean) => void): () => void
```

One observer for all elements. Returns the function that stops it. Where there is no observer everything counts as seen.
