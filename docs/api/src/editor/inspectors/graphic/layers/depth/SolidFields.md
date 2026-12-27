# src/editor/inspectors/graphic/layers/depth/SolidFields.tsx

A thing with depth.

## SolidFields

```tsx
export function SolidFields({ part, n, model, asset, put }): JSX.Element
```

Its material, how deep it is and how it is turned around. A 3D file has its own depth and its own materials, and a choice of its movements when it has some.

### Behaviours

- `has a material and a depth, and no flat shadow`
- `is not offered for flat parts of the same graphic`
- `plays one of its movements, or stands still`
- `is swapped for another one, never for a flat picture, and keeps its own material`
