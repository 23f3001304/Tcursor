# src/editor/panels/graphics/shelves.ts

The shelves of the Graphics page.

## GraphicShelf

```ts
export type GraphicShelf = "yours" | "style" | "numbers" | "charts" | "diagrams" | "figures" | "solids"
```

The key of a shelf.

## GRAPHIC_SHELVES

```ts
export const GRAPHIC_SHELVES: readonly { value: GraphicShelf; label: string }[]
```

All of them in the order of the page, for the picker.

## thingsOn

```ts
export const thingsOn = (label: string): Thing[]
```

The ready-made graphics of a group, by its name.
