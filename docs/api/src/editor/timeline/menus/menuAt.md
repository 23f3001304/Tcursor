# src/editor/timeline/menus/menuAt.ts

Chooses the menu for a right click on the timeline.

## menuAt

```ts
export function menuAt(p: ShellProps, hit: Hit | null, track: TrackId | null, t: number, at: MenuPoint): MenuSpec
```

A block that can be edited gets `clipMenu`; anything else gets `placeMenu`. The pick may not have rendered yet, so if the block is not in `p`'s picks the menu is built as if it were (`withPicks`).

### Used by

- `useLine.ts`.
