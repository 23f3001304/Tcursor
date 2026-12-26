# src/editor/controls/fields/TimeField.tsx

A text box for a time, shown as `m:ss.s`.

## TimeField

```tsx
export function TimeField({ label, value, onChange, digits = 1 }): JSX.Element
```

`value` and `onChange` are in milliseconds. `digits` is the number of decimals shown.

The typed text is kept apart until Enter or blur, so a half typed time is never applied. Focus selects the whole text. Escape drops the edit and does not reach the rest of the editor. Text that did not change, or that `parseClock` refuses, changes nothing. An unchanged field must not be written back, because the shown time is rounded.
