# src/editor/inspectors/camera/CameraMoveInspector.tsx

The page of a camera move.

## CameraMoveInspector

```tsx
export function CameraMoveInspector({ move, moves, dur, ids, onApply }): JSX.Element
```

- **Size**, **Across** and **Down**, as shares of the picture. The place is left out when several moves are picked, or they would all land on one spot.
- **Shape**: four cards. Same means the shape the layout gives the camera at that moment.

Fine-tune has the curve, the corners of the round shape, and the time it gets there. A move has no way out, so only the first of a preset's two curves is written. Its length is the distance from the move before, so the graph cannot change it.
