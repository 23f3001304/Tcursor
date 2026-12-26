# src/editor/inspectors/text/fields/SpotGrid.tsx

## SpotGrid

```tsx
export function SpotGrid({ value, onChange }: { value: TextAnchor; onChange: (v: TextAnchor) => void }): JSX.Element
```

The picture with nine places in it: a dot for each, a bar where the text is. It is one group of radio buttons. Left and right arrows go through all nine, up and down move one row.
