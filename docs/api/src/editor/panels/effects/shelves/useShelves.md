# src/editor/panels/effects/shelves/useShelves.ts

Moves around on the long Effects page and knows which shelf is in view.

## inView

```ts
export function inView(edges: readonly Edge[], line: number, atEnd: boolean): ShelfKey
```

The shelf you are looking at: the last one that has reached the bar, or the last of all at the very end of the page, which may be too short to reach it.

## beginAt

```ts
export const beginAt = (key: ShelfKey): void
```

The Effects page begins at that shelf the next time it opens. The Cursor page uses it for click effects and the ask field for a setting.

## useShelves

```ts
export function useShelves(page: RefObject<HTMLElement | null>): { here: ShelfKey; goTo: (key: ShelfKey) => void }
```

`goTo` glides to a shelf, or jumps there for people who want less motion. While it glides `here` already names the goal, so the picker does not run through everything on the way.
