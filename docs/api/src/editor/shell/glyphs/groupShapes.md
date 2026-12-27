# src/editor/shell/glyphs/groupShapes.tsx

The icon of each group of effects, and the one of graphics.

## GroupShape

```ts
export interface GroupShape { soft: string; solid: string }
```

Two SVG paths on a 24 by 24 grid: the pale part and the solid part.

## Shaped

```ts
export type Shaped = LookGroup | "graphics"
```

What has such an icon.

## GROUP_SHAPES

```ts
export const GROUP_SHAPES: Record<Shaped, GroupShape>
```

Paths and not elements, because the timeline draws the same shapes on its canvas (`timeline/paint/marks.ts`).

## GROUP_MARKS

```tsx
export const GROUP_MARKS: Record<Shaped, ReactNode>
```

The same shapes as SVG, for `SHAPES` in `shapes.tsx`.
