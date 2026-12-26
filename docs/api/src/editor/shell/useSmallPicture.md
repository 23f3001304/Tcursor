# src/editor/shell/useSmallPicture.ts

A small copy of a picture for backdrops and thumbnails.

## useSmallPicture

```ts
export function useSmallPicture(url: string): string
```

A 240 px wide JPEG data URL, or `""` until the first one is ready. A small copy is cheap to blur and to repeat in many places. The last copy stays while a new picture loads.
