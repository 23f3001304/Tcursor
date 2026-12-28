# src/editor/inspectors/made/formulas/Formulas.tsx

The fold for the curious: everything an effect is made of, to be written over.

## Formulas

```tsx
export function Formulas({ made, free, send }: { made: Made; free: boolean; send: (change: MadeChange) => Promise<unknown> }): JSX.Element
```

The parts, then the flash of an effect that has one, then the sliders the formulas can use, then the help. One card is open at a time. When a formula is wrong its part opens by itself. `free` is true on a text.

### Behaviours

- `waits for a pause and keeps what makes sense`
- `says what is wrong under the formula that is wrong, and keeps nothing`
- `adds a slider and a part`
