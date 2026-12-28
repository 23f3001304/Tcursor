# src/editor/inspectors/made/formulas/KnobCard.tsx

One slider: its name, its name in the formulas, its ends, its usual value, and the names it has when it is a choice.

## KnobCard

```tsx
export function KnobCard({ at, draft, open, onOpen }): JSX.Element
```

The short name is only taken over when it is left. The formulas follow it, and half a name could be one they already use for something else.

### Behaviours

- `takes the value of a slider along when its short name changes`
