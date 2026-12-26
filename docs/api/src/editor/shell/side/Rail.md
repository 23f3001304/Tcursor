# src/editor/shell/side/Rail.tsx

The column of section buttons.

## Rail

```tsx
export function Rail({ section, hasWebcam, wallpaper, openSection }): JSX.Element
```

One button per section from `sectionsFor`, so Camera is missing without a webcam. The current one has `aria-current`, which the `Slab` behind it follows. The Background tile shows the wallpaper.
