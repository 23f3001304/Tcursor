# src/editor/panels/effects/shelves/useShelves.ts

Moves around on a long page, Effects or Graphics, and knows which shelf is in view.

## inView

```ts
export function inView<K extends string>(edges: readonly Edge<K>[], line: number, atEnd: boolean, first: K): K
```

The shelf you are looking at: the last one that has reached the bar, or the last of all at the very end of the page, which may be too short to reach it. `first` is for a page that has none yet.

## beginAt

```ts
export const beginAt = (key: string): void
```

The page with that shelf begins there the next time it opens. The Cursor page uses it for click effects and the ask field for a setting.

## useShelves

```ts
export function useShelves<K extends string>(page: RefObject<HTMLElement | null>, first: K): { here: K; goTo: (key: K) => void }
```

`goTo` glides to a shelf, or jumps there for people who want less motion. While it glides `here` already names the goal, so the picker does not run through everything on the way.
