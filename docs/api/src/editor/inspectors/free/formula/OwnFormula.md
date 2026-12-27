# src/editor/inspectors/free/formula/OwnFormula.tsx

The fold for formulas of your own, last in each part.

## OwnFormula

```tsx
export function OwnFormula({
  id,
  label,
  note,
  slots,
  extra,
  ...p
}: FreeProps & {
  id: string;
  label?: string;
  note?: string;
  slots: readonly Slot[];
  extra?: (slot: Slot) => ReactNode;
}): JSX.Element
```

A list of what the formula is for, the field, and beneath it the names and functions it knows. It opens at one that is in use.

- While typing, `free_text_try` says whether the engine takes it. If not, the reason stands under the field and the text keeps the last formula that worked.
- `extra` is what a slot needs next to its field.
- `label` names the fold, Own formula when nothing is said, and `note` is what it says while it is closed: else the formulas in use.

### Behaviours

- `shows a formula that does not work, and does not keep it`
