# src/editor/timeline/menus/effects/addEffect.tsx

"Add an effect" in the right click menus.

## addEffect

```tsx
export function addEffect(p: ShellProps, t: number, rect?: Rect4): MenuRow
```

Adds at `t`. Seven effects are in sight. All the others, the ready-made ones and the mixes are in `rest`, so typing a name finds them. On the picture `rect` is the box around the press, and the seven are ones that point something out. "All effects…" goes to that moment and opens the page.

### Used by

- `placeMenu.tsx`, `src/editor/stage/pick/pictureMenu.tsx`.
