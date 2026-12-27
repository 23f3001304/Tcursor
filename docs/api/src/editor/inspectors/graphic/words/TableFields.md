# src/editor/inspectors/graphic/words/TableFields.tsx

The tables of a graphic.

## TableFields

```tsx
export const TableFields: ({ art, send }: GraphicProps) => JSX.Element
```

The rows of every table, a button for one more, the names of the columns where the chart has some, and what stands behind each number. Two quick changes do not undo each other, because the next one starts from the last that was sent.
