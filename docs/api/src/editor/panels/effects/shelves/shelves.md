# src/editor/panels/effects/shelves/shelves.ts

What stands on the Effects page, and in what order. Everything is on one long page: nothing is behind a tab.

## ShelfKey

```ts
export type ShelfKey = "basics" | "studio" | "colour" | "mixes" | "yours" | Exclude<LookGroup, "own">;
```

One shelf of the page.

## SHELVES

```ts
export const SHELVES: readonly { value: ShelfKey; label: string }[]
```

The shelves from the top down: Basics, Studio, the seven groups of the catalogue with Colour after Light, Mixes and Yours.

## shelfName

```ts
export const shelfName = (key: ShelfKey): string
```

The heading of a shelf.

## partsOf

```ts
export function partsOf(key: ShelfKey, things: readonly Thing[]): { name: string; things: Thing[] }[]
```

The small headings inside a shelf. Studio has the groups of the ready-made effects. Words has the groups of the ready texts, where the effects that draw their letters stand too, and then "More word effects". A group without anything is left out, and every other shelf is one part.

## shelfOf

```ts
export function shelfOf(t: Thing): ShelfKey
```

Where a thing stands. Ready-made ones are under Studio, those that work on words under Words, kept ones under Yours, and the four older effects under Point out.
