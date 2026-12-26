# src/editor/panels/cursor/useGlyphFit.ts

Sizes a cursor picture by the pixels that are really drawn in it.

## useGlyphFit

```ts
export function useGlyphFit(src: string, plate: number, fitW: number, fitH: number): CSSProperties
```

Loads the image, finds its visible bounds and returns an absolute position that fits those bounds into `fitW` by `fitH` on a square tile of `plate`. Until then, or when the pixels cannot be read, the whole image is shown contained.

### Used by

- `PackFace.tsx` and `TryCursor.tsx`.
