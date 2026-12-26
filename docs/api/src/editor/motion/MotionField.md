# src/editor/motion/MotionField.tsx

The curve controls that the zoom, layout, camera move and text pages share, so a preset lands the same way in all of them: the graph (`graph/MotionGraph.md`), the preset picker (`PresetRow.md`), and a Bounce slider when the curve is a spring (`bounce.md`).

## MotionField

```tsx
export function MotionField({ input, easing, easingOut, retimeable = true, onPatch }: {
  input: GraphInput;
  easing: string;
  easingOut?: string | null;
  retimeable?: boolean;
  onPatch: (patch: GraphPatch) => void;
}): JSX.Element
```

- `input`: the region as the graph draws it.
- `easing`, `easingOut`: the pair the picker names. Nothing for `easingOut` means the same curve both ways.
- `retimeable`: `false` for a camera move.
- `onPatch`: gets both curves from a preset or the slider, and one end from the graph. The page turns it into its own op.

It returns a fragment, so its three controls sit in the page's Fine-tune with the page's own distances.
