# src/editor/timeline/add/useCarry.ts

Dragging a card from a list onto the timeline.

## useCarry

```ts
export function useCarry(line: Engine | null, land: (thing: Thing, spot: Spot) => void, done?: () => void): Carry
```

Spread `bind(thing)` on a card. A drag starts after 6px, so a plain click still works. Over the timeline the engine shows where it would land and the chip hides. `land` is called only when there is a spot; `done` after any drag that ends with the button released. Escape cancels.

**The click that ends a drag is swallowed.** Without this the dropped thing would be added a second time.

## Carry

```ts
export type Carry = ReturnType<typeof useCarry>
```

## CarryGrip

```ts
export type CarryGrip = ReturnType<Carry["bind"]>
```

The pointer handlers for one card.

### Behaviours

`useCarry.test.tsx`: a dropped card is added once; a plain click still works right after a drag; nothing is added off the timeline; Escape lets go.
