# src/hud/demo/StepRow.tsx

One step of a demo that can be changed.

## StepRow

```ts
export function StepRow({ step, nth, wrong, onChange, onUp, onRemove }: {
  step: DemoStep; nth: number; wrong: string | null; onChange: (s: DemoStep) => void;
  onUp?: () => void; onRemove: () => void;
}): JSX.Element
```

- What it does is a picker. Under it are only the fields that this kind of step has.
- `wrong` is why it failed the last time. The row then comes into view.
- Without `onUp` it is the first step and cannot move up.

### Used by

- `src/hud/demo/DemoPage.tsx`.
