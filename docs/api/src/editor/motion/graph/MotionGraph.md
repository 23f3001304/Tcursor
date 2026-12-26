# src/editor/motion/graph/MotionGraph.tsx

The curve of one picked thing, drawn as an svg that can be edited: the way in, the hold, the way out, and faint ends of the neighbours. `MotionField.tsx` mounts it above the preset picker.

## MotionGraph

```tsx
export function MotionGraph({ input, onCommit, retimeable = true }: {
  input: GraphInput;
  onCommit: (patch: GraphPatch) => void;
  retimeable?: boolean;
}): JSX.Element
```

- `input` is the thing in the graph's own terms (`graphModel.md`). The class `e-mg-<lane>` sets the colour in `motion.css`.
- `onCommit` gets a patch at the end of a drag, on an arrow key, on Delete and on a double-click.
- `retimeable` is `false` for a camera move, whose length is the distance between two moves.

The drawing order is: rest line, neighbours, filled area, dashed hold, curves, the playhead's bead, points. A point is a small ring with an invisible circle of 11px around it to grab. The two tangent handles show only for the selected point, so a curve with three points stays readable at 212px.

The `<title>` is the only instruction: drag a point to shape the move, double-click to add one.
