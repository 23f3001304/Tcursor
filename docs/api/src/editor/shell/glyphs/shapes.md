# src/editor/shell/glyphs/shapes.tsx

The drawings and colours of the glyphs.

## Mark

```ts
export type Mark =
  | "background"
  | "cursor"
  | "camera"
  | "captions"
  | "effects"
  | "sound"
  | "voice"
  | "music"
  | "zoom"
  | "recording"
  | "layout"
  | "text"
  | "blur"
  | "pixelate"
  | "highlight"
  | "spotlight"
  | "cut"
  | "speed"
  | "graphics"
  | LookGroup;
```

The name of a glyph. The groups of effects (`LookGroup`) are marks too.

## Hue

```ts
export type Hue = "ink" | "green" | "amber" | "pink" | "cyan" | "blue" | "teal";
```

## HUE_OF

```ts
export const HUE_OF: Record<Mark, Hue>
```

The colour of each mark. Related things share one, such as all the effects.

## SHAPES

```tsx
export const SHAPES: Record<Mark, ReactNode>
```

The SVG content of each mark on a 24 by 24 grid. The class names (`g-cut`, `g-arrow` and others) are hooks for the stylesheet.
