# src/editor/panels/cursor/PackFace.tsx

The arrow picture that stands for a cursor pack.

## PackFace

```tsx
export function PackFace({ src }: { src: string }): JSX.Element
```

A 34 px tile. The glyph is fitted by its visible pixels (`useGlyphFit`), so packs with much empty space look the same size. An empty `src` gives an empty tile.
