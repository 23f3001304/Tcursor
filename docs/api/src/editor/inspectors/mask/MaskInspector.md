# src/editor/inspectors/mask/MaskInspector.tsx

The page of a blur, a pixelate or a highlight.

## MaskInspector

```tsx
export function MaskInspector({ effect, usualDim, room, onApply, onCover }): JSX.Element
```

- A blur or pixelate has **Blur / Squares** and **Strength**, 0 to 100% on the scale of `model/strength.ts`, the same number the timeline's quick bar shows.
- A highlight has **Darkness** instead. Until it sets its own it shows `usualDim`, the spotlight's.

`onCover` swaps the kind, which takes more than one op (`shell/side/ItemPage.md`). Everything else is in `MaskTuning.md`.
