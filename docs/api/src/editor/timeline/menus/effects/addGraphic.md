# src/editor/timeline/menus/effects/addGraphic.tsx

"Add a graphic" in the right-click menus.

## addGraphic

```tsx
export function addGraphic(p: ShellProps, t: number): MenuRow
```

What the user brought first, a few ready-made ones, and the way to the page. All others answer to their name when it is typed.

### Behaviours

- `shows a few, and finds every other one by its name`
- `begins with what the user brought`
- `opens the whole page at that moment`
- `is on the effects track, the film and the picture`
