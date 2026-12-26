# src/editor/inspectors/time/SpeedInspector.tsx

## SpeedInspector

```tsx
export function SpeedInspector({ spans, ids, room, onApply }): JSX.Element
```

The page of a speed change: four cards, and one line with what it does to the length. Fine-tune has any other speed from 0.25 to 8 times, which catches on the round numbers (`snapFactor`), and Start and End. The length adds up all the picked ones.
