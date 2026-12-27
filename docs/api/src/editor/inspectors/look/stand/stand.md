# src/editor/inspectors/look/stand/stand.ts

How the words of a ready-made title stand, for its page. The engine's half is `edit/stand.md`.

## WholeStand

```ts
export type WholeStand = Required<Stand>;
```

With every value filled in.

## canStand

```ts
export const canStand = (e: Pick<LookEntry, "key" | "place">): boolean
```

Whether its words can be moved this way: every title except a free text, which has its own place and opacity.

## wholeStand

```ts
export const wholeStand = (e: LookEntry, s: Stand | undefined): WholeStand
```

What was changed, over what is usual. Dim and blur begin at what the title does by itself (`behind` in the catalogue).

## placeNote

```ts
export const placeNote = ({ at, turn }: WholeStand): string
```

What the closed fold says: moved, turned, or nothing.
