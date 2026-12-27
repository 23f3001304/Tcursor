# src/editor/inspectors/look/stand/StandFields.tsx

How the words of a ready-made title, or a whole graphic, stand on the picture.

## StandFields

```tsx
export function StandFields({ look, entry, what, dims, send }): JSX.Element
```

Opacity, brightness and size of the words, how dark and how soft the picture behind them gets, and a fold for their place and turn with a button that puts them back. A double click on a slider puts that one back. For a graphic the part has another name (`what`), and the picture behind it is dimmed elsewhere (`dims`).
