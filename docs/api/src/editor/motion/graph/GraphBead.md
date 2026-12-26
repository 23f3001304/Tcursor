# src/editor/motion/graph/GraphBead.tsx

The dot that runs along the curve while the video plays.

## GraphBead

```tsx
export function GraphBead({ model, input }: { model: GraphModel; input: GraphInput }): JSX.Element
```

It subscribes to the time store and writes `cx` and `cy` straight to the circle, so playback does not render React sixty times a second. Outside the thing's own time the dot is hidden (`pointAt` returns `null`).
