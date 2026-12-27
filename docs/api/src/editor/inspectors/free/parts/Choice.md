# src/editor/inspectors/free/parts/Choice.tsx

The two ways to choose.

## Choice

```tsx
export const Choice = <T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: Option<T>[];
  onChange: (v: T) => unknown;
}): JSX.Element
```

A few short answers next to their label.

## Pick

```tsx
export const Pick = <T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: Option<T>[];
  onChange: (v: T) => unknown;
}): JSX.Element
```

A list, for more or longer ones.
