# src/editor/stage/StageEmpty.tsx

## StageEmpty

```tsx
export function StageEmpty(): JSX.Element
```

The stage until the preview file exists: one quiet bar that runs back and forth, and "Preparing the preview". No brand mark, because the editor carries none anywhere. With reduced motion the bar stands still.

### Used by

- `src/editor/stage/Stage.tsx` - when there is no `src` and no error.
