# src/editor/inspectors/parts/Seconds.tsx

## Seconds

```tsx
export function Seconds({ label, ms, max = 4000, none = "None", onChange }): JSX.Element
```

A slider for a short length of time: milliseconds in and out, seconds on screen, in steps of 0.05 s. It reads `none` at 0. The range grows when the value is already past `max`, so an old project never loses a longer one by being opened.
