# src/editor/inspectors/graphic/layers/Layers.tsx

The parts of a graphic.

## Layers

```tsx
export function Layers(p: GraphicProps): JSX.Element | null
```

All parts by name, the top one first, and what lies in a group or a stage below it. One is open at a time. Something the user brought is named by its kind and its name, and a graphic in the graphic by what it shows.
