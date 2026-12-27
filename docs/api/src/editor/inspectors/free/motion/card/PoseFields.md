# src/editor/inspectors/free/motion/card/PoseFields.tsx

The changes of a pose, one slider each.

## PoseFields

```tsx
export function PoseFields({
  pose,
  onChange,
  onDrop,
}: {
  pose: Partial<Pose>;
  onChange: (change: Partial<Pose>) => unknown;
  onDrop: (key: PoseKey) => unknown;
}): JSX.Element
```

Only those that are in use, with a cross. The list adds another and gives it a value that shows at once. One that is dragged back to rest stays until the page is left.
