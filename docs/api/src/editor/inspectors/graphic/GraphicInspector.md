# src/editor/inspectors/graphic/GraphicInspector.tsx

The page of a picked graphic.

## GraphicPageProps

```ts
export interface GraphicPageProps extends ItemProps { look: Graphic; edits: LookEdits; onRemove: () => void }
```

## GraphicInspector

```tsx
export function GraphicInspector({ look, ids, room, onApply, edits, onRemove }: GraphicPageProps): JSX.Element
```

Its words and tables, those of each graphic that lies in it, its style and colours, all of it as one thing, what is behind it, its times and its layers. Then what can be done with it: swap it, ask the AI, keep it, reset or remove it. With several picked only what they share is there.

The engine leaves out a change that it does not understand, so every change is tried first (`graphicTry`), and what is wrong with it is said at the top.

### Behaviours

- `are typed as they are read, and a number still counts up`
- `say why a change did not work, and send nothing`
- `takes a new value, but nothing that is not a number`
- `does not lose the first of two quick changes`
- `gets a row, loses one, and moves one`
- `changes the icon of a row`
- `changes its style and its background`
- `goes back to the colours of the style only when it has others`
- `dims the picture in one place only`
- `lists its parts from the top one down, and changes one of them`
- `does not write over a number that moves by itself until that is asked for`
- `takes a part away`
- `has its words, its table and its own place to be swapped`
- `is swapped, kept for later, and handed to the AI`
- `shows only what several have in common`
