# src/editor/shell/settings/MovementFields.tsx

How things move in this project: five named movements, drawn as their curves.

## curvePath

```ts
export function curvePath(easing: string): string
```

The SVG path of an easing in a 56 by 36 box, sampled through the same `ease` the preview uses. There is room above and below the curve for one that overshoots.

## Curve

```tsx
function Curve({ easing, picked }: { easing: string; picked: boolean }): JSX.Element
```

One card's curve. It draws itself when its card becomes the picked one, and stands still with reduced motion.

## MovementFields

```tsx
export function MovementFields({ value, onChange, onApplyToAll }: {
  value: MotionSettings; onChange: (v: MotionSettings) => void; onApplyToAll: () => void;
}): JSX.Element
```

Picking a card writes the name and both curves together. Which card is lit is worked out from the curves (`presetOf`), not from the stored name: after a curve was changed by hand, no card is lit.

The movement is what new zooms, layouts and camera moves start with. The button puts it on every one already in the video, as one undo step, and says so until the movement changes.
