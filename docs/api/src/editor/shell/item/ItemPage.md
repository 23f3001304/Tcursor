# src/editor/shell/item/ItemPage.tsx

The sidebar page of whatever is picked on the timeline. It chooses the page for the kind and hands every page the same three things, so a page never has to know how many things are picked.

## ItemPage

```tsx
export function ItemPage({ p, picked }: { p: ShellProps; picked: Picked }): JSX.Element | null
```

- `ids`: everything picked.
- `room`: the free time around a single picked thing, from the end of the one before to the start of the one after, on its own row (`timeline/model/place.ts`). It is `null` when several are picked, and that is what hides the times and the places that belong to one thing.
- `onApply`: `applyOp` with `fanOut` in front, so a change to the first one reaches all of them. Ops that `fanOut` leaves alone (removals, clears, batches) are built for every id by the page itself with `applyEach` (`inspectors/parts/item.md`).

Things of different kinds have no settings in common, so they get one sentence instead of a page. A caption returns `null`: `usePicks` opens the captions page for it.

**Blur to squares.** A mask's kind has no op that changes it. `onCover` sends one batch that adds the new masks, copies the settings and removes the old ones (`inspectors/mask/maskModel.md`), then picks the new ids so the page stays open.

The page art is in `inspectors/items.css`, imported here.
