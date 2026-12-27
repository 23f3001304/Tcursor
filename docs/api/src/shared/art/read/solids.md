# src/shared/art/read/solids.ts

What the page needs to know about parts with depth. The numbers follow the engine (`export/looks/ink/art/stage/body`).

## STUFFS

```ts
export const STUFFS: readonly { value: Stuff; label: string }[]
```

The materials by the names on the page.

## hasDepth

```ts
export const hasDepth = (p: Part): boolean
```

Not a line, and nothing that is only an outline: those are tubes in a stage.

## usualDepth

```ts
export function usualDepth(p: Part, n: number, drawing = false): number
```

How deep a part is when it says nothing, so the slider begins where the picture is.

## actOf

```ts
export function actOf(act: string | undefined, moves: readonly string[]): string
```

The movement that is played, by its name or a piece of it. Empty when it stands still.

### Behaviours

- `are known by the stage they stand in, however deep in a group`
- `are as deep as the engine makes them when nothing is said`
- `find a movement by a piece of its name, as the engine does`
