# src/editor/inspectors/graphic/parts/Cell.tsx

One field of a table.

## Cell

```tsx
export function Cell({ label, value, placeholder, number, max, onChange }): JSX.Element
```

What is typed is sent after a short pause and when the field is left. A number is only sent once it is one, so a half-typed one changes nothing.
