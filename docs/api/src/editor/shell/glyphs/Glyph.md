# src/editor/shell/glyphs/Glyph.tsx

The filled icons of the editor's sections and things.

## Glyph

```tsx
export const Glyph: ({ of, size }: { of: Mark; size: number }) => JSX.Element
```

Draws `SHAPES[of]` filled with the gradient of its hue.

## GlyphDefs

```tsx
export const GlyphDefs: () => JSX.Element
```

The gradients, defined once for the whole editor. Glyphs point at them by id, so it must be mounted. It also holds the gradients of the sidebar's `Slab`. The colours are CSS variables, so they follow the theme.
