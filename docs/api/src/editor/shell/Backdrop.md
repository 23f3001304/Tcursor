# src/editor/shell/Backdrop.tsx

The soft light behind the whole window, made from the video's background picture.

## Backdrop

```tsx
export const Backdrop: ({ url }: { url: string }) => JSX.Element
```

A new picture cross-fades over the old one. An empty `url` shows nothing. It is memoised so editor redraws do not touch it.

### Used by

- `EditorShell.tsx` and `hud/Hud.tsx`.
