# src/editor/inspectors/made/formulas/parts/PartSettings.tsx

What a part has besides its formulas.

## PartPlace

```tsx
export interface PartPlace { on: On; free: boolean }
```

Where the effect lies, which decides what makes sense to offer.

## PixelSet

```tsx
export function PixelSet({ v, place, put }): JSX.Element
```

The edge is only asked about when a formula moves the picture.

## SheetSet

```tsx
export function SheetSet({ v, place, put }): JSX.Element
```

What lies on the sheets and behind them, how many there are, how finely they are divided and how wide the camera sees.
