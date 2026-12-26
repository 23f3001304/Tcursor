# src/editor/stage/StageGuides.tsx

## StageGuides

```tsx
export function StageGuides({ x, y }: { x: number | null; y: number | null }): JSX.Element
```

The yellow lines that show what a dragged frame has snapped to, as fractions of the picture. Each fades in and out over 100ms and is only there while the drag is snapped. Arranging a layout and placing a mask use the same lines, so snapping looks like one idea.

### Used by

- `src/editor/stage/arrange/ArrangeOverlay.tsx`
- `src/editor/stage/mask/MaskOverlay.tsx`
