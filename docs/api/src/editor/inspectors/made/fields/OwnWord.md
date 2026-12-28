# src/editor/inspectors/made/fields/OwnWord.tsx

The word of an effect that uses letters as shapes, such as "Through the word".

## OwnWord

```tsx
export function OwnWord({ word, send }: { word: Word; send: (change: MadeChange) => Promise<unknown> }): JSX.Element
```

What it says, its letters and how heavy they are. Each change leaves the other two as they are.

### Behaviours

- `writes the word of an effect in letters of its own`

### Used by

`MadeInspector`
