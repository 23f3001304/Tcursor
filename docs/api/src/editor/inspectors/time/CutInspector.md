# src/editor/inspectors/time/CutInspector.tsx

## CutInspector

```tsx
export function CutInspector({ cuts, ids, room, onApply }): JSX.Element
```

The page of a cut: how much it hides, that nothing is deleted, and a button that brings it back. With several cuts picked it adds them up and brings all of them back in one step. Fine-tune holds Start and End, so it is left out when there is no single cut to time.
