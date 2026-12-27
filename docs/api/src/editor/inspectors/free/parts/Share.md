# src/editor/inspectors/free/parts/Share.tsx

A slider in percent for a value the engine keeps as a part of 1.

## Share

```tsx
export const Share = ({
  label,
  value,
  min = 0,
  max = 1,
  usual,
  disabled,
  onChange,
}: {
  label: string;
  value: number;
  min?: number;
  max?: number;
  usual?: number;
  disabled?: boolean;
  onChange: (v: number) => unknown;
}): JSX.Element
```

`usual` is where a double click puts it back.
