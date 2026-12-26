# src/editor/timeline/menus/kinds/zoomItems.tsx

Menu rows for picked zooms.

## zoomItems

```tsx
export function zoomItems(p: ShellProps, zoom: Zoom, hits: Picked["hits"]): MenuItem[]
```

Amount, movement and Follow the cursor. Turning follow off for a single zoom also turns on aiming, so its point can be placed.
