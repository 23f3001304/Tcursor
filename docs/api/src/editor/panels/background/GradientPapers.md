# src/editor/panels/background/GradientPapers.tsx

The gradient backgrounds, ready made or your own.

## GradientPapers

```tsx
export function GradientPapers({ bg, thumbs, setBg }): JSX.Element
```

The cards are the gradient thumbnails from the backend. The controls for your own gradient (first, middle and last colour, direction) show after "Your own", or when the current gradient matches no card. A gradient without a middle colour shows the average of the two ends in the middle field and stores one only when it is changed.
