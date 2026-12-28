# src/editor/timeline/menus/effects/changeOver.tsx

"Change over with…" in the right click menus.

## changeOver

```tsx
export function changeOver(p: ShellProps, t: number, near?: number): MenuRow | null
```

`null` when no join is near `t`. It shows a few that suit most films (`FEW_READY`, `FEW`) and the one that is there with a tick. "All change-overs…" opens the page of effects at the join, and typing finds each of them by its name or its group. Choosing another swaps it, "Nothing" removes it.

### Used by

- `placeMenu.tsx`, `clipMenu.tsx`.
