# src/editor/inspectors/free/look/Tones.tsx

Rows of colours.

## nextTone

```tsx
export const nextTone = (tones: readonly string[]): string
```

The colour a new dot begins with: one that is not there yet.

## Tones

```tsx
export function Tones({
  label,
  tones,
  least = 0,
  most,
  none = "As the letters",
  first,
  onChange,
}: {
  label: string;
  tones: readonly string[];
  least?: number;
  most: number;
  none?: string;
  first?: string;
  onChange: (tones: string[]) => unknown;
}): JSX.Element
```

A dot for each colour, with a minus and a plus. A colour is kept when the colour window has been still for a moment.

## OneTone

```tsx
export const OneTone = ({
  label,
  tone,
  first,
  none,
  onChange,
}: {
  label: string;
  tone: string | null;
  first?: string;
  none?: string;
  onChange: (tone: string | null) => unknown;
}): JSX.Element
```

The same for a colour that may be missing, `null` is as the rest.
