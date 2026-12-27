# src/editor/inspectors/graphic/layers/PartFields.tsx

The settings of one part.

## PartFields

```tsx
export function PartFields({ art, send, placed }: GraphicProps & { placed: Placed }): JSX.Element
```

Its text, icon or picture, its colour, and its size, place, turn, opacity and shadow. A stage has `depth/StageFields`, and what stands in one has `depth/SolidFields` in place of the shadow. A 3D file is only swapped for another one. A part that is there once for each row says so.
