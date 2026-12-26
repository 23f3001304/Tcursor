# src/editor/inspectors/layout/LayoutInspector.tsx

The page of a layout.

## LayoutInspector

```tsx
export function LayoutInspector({ seg, segs, presets, arrangeOn, onArrange, ids, room, onApply }): JSX.Element
```

- **Layout**: four cards with a small picture of the screen and the camera. Picking one also clears what was arranged by hand (`layoutOps`), so the card always gives what its picture shows, and this is also the way back from an arrangement. No card is lit while the layout is arranged by hand.
- **Arrange by hand** turns on dragging in the picture. While it is on, one sentence says how it works and how to stop. Only for a single picked layout.

Fine-tune has the curve, how long it takes to arrive and to leave, a switch each for the screen and the camera, and Start and End. The last of the two cannot be hidden.
