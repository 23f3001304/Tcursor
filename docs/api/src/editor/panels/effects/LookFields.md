# src/editor/panels/effects/LookFields.tsx

The colour look of the whole video.

## NO_GRADE

```ts
export const NO_GRADE: GradeSettings
```

No preset, no change. What "Reset colours" writes.

## hasDrifted

```ts
export function hasDrifted(g: GradeSettings): boolean
```

True when a preset is chosen but a slider was moved off the preset's own values. No card is then lit. Always false for `none`.

## LookFields

```tsx
export function LookFields({ grade, picture, onChange }): JSX.Element
```

Picking a card writes the preset with its own brightness, contrast and dark edges (`seedOf`), so the sliders show what is applied. The sliders are under Fine-tune. The card pictures use a CSS filter and are only a hint of the look.
