# src/editor/timeline/menus/effects/changeOver.tsx

"Change over with…" in the right click menus.

## changeOver

```tsx
export function changeOver(p: ShellProps, t: number, near?: number): MenuRow | null
```

`null` when no join is near `t`. It lists the ready-made ones and then every change-over of the catalogue, with a tick at the one that is there. Choosing another swaps it, "Nothing" removes it.

### Used by

- `placeMenu.tsx`, `clipMenu.tsx`.
