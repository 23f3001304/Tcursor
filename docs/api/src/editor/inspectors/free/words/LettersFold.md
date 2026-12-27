# src/editor/inspectors/free/words/LettersFold.tsx

The fold with the details of letters and lines.

## MOST_SLANT

```tsx
export const MOST_SLANT = 10
```

## NARROWEST

```tsx
export const NARROWEST = 25
```

## WIDEST

```tsx
export const WIDEST = 151
```

## isCut

```tsx
export const isCut = (font: string): boolean
```

Whether these letters can be cut to any width, slant and roundness.

## LettersFold

```tsx
export function LettersFold({ w, send }: FreeProps): JSX.Element
```

### Used by

`WordsTab`
