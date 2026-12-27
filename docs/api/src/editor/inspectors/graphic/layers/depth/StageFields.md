# src/editor/inspectors/graphic/layers/depth/StageFields.tsx

How a stage is looked at.

## StageFields

```tsx
export function StageFields({ part, put }): JSX.Element
```

From the side, from above and how close, and whether there is a floor that carries the shadows. A camera that moves is only stopped when "Set by hand" is pressed.

### Behaviours

- `is looked at from another side, but a camera that moves is only stopped on purpose`
- `has a floor or none`
- `shows its words and rows like those of a flat graphic`
