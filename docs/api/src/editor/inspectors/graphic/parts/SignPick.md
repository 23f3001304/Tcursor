# src/editor/inspectors/graphic/parts/SignPick.tsx

Picks an icon.

## SignArt

```tsx
export function SignArt({ of, size }: { of: Sign | null; size: number }): JSX.Element
```

The icon itself, as lines or as a solid shape.

## SignButton

```tsx
export function SignButton({ label, name, open, onOpen }): JSX.Element
```

The icon of a row, which opens the search below it.

## SignPick

```tsx
export function SignPick({ value, onPick }: { value: string; onPick: (name: string) => void }): JSX.Element
```

A search over all icons. It begins with those that are like the one that is there.
