# src/editor/controls/fields/Colors.tsx

A row of colour dots with a last dot for any other colour.

## Rgb

```ts
export type Rgb = [number, number, number];
```

## rgbCss

```ts
export const rgbCss: (c: Rgb) => string
```

`rgb(r, g, b)`. Also how two colours are compared here.

## NamedColor

```ts
export interface NamedColor { name: string; rgb: Rgb }
```

## Colors

```tsx
export function Colors({ label, value, options, onChange, disabled = false }): JSX.Element
```

The dots are a `radiogroup`. The last dot is a colour input. While the value is one of the options it shows a picker icon; otherwise it shows the value itself and is marked on.
