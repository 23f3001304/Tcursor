# src/editor/inspectors/made/EffectTab.tsx

The tab Effect on the page of a free text.

## EffectTab

```tsx
export function EffectTab({ look, one, own, pics, ids, edits, send }): JSX.Element
```

A text without an effect gets the ready-made ones that work on words. With one it is the page of that effect (`MadeInspector.md`) without the times, which belong to the text, and with a button that takes it off.

### Behaviours

- `offers the ones that work on words to a text without one`
- `has the name, the sliders and the way to take it off`
- `leaves the times and the rest of the text to the other tabs`

### Used by

`FreeTextInspector`
