# src/editor/panels/sound/say/HowFields.tsx

How something is said.

## paceText

```tsx
const paceText = (v: number): string =>
  v === 100 ? "As it speaks" : `${Math.abs(v - 100)}% ${v < 100 ? "slower" : "faster"}`;
```

The pace in words.

## HowFields

```tsx
export function HowFields({ of, told, onChange, }: { of: Say; told: boolean; onChange: (change: Partial<Say>) => void; })
```

The pace, and a line for words such as "calm and close" where the voice understands them.
