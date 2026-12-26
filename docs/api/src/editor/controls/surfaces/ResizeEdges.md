# src/editor/controls/surfaces/ResizeEdges.tsx

Invisible grips on the edges and corners of the editor window. The window is frameless and transparent, so it resizes itself.

## ResizeEdges

```tsx
export function ResizeEdges(): JSX.Element
```

Eight grips (`e-rz e-rz-<dir>`, styled in `editor.css`). The direction letters say which edges move.

- At the start it reads the window's position and size once, in logical pixels. Each move is measured from that start, so errors do not add up. Only the left button starts a resize.
- That read takes a moment. If the button is released first, the resize never starts, so the window cannot stick to a pointer that is no longer held. Test: `ResizeEdges.test.tsx`.
- The window is changed at most once per frame, because pointer moves arrive faster than that.
- The size never goes under `LEAST` (880 by 560). Dragging the left or top edge also moves the window, so the other edge stays put.

### Used by

- `shell/EditorShell.tsx`.
