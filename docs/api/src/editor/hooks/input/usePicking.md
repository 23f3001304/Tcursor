# src/editor/hooks/input/usePicking.ts

Showing in the picture what an effect is for.

## Pick

```ts
interface Pick { // The blocks it is for, and whether they are for all but it. ids: readonly string[]; rest: boolean; // An object that is there already and gets another shape. id: string | null; name: string; draft: FilmObject | null; // What is lit, as a white picture, once it was found. A box needs none. shape: string | null; busy: boolean; why: string; }
```

The object that is being picked, with its shape, and the blocks it is for. Nothing of it is in the project before `done`.

## Picking

```ts
interface Picking { pick: Pick | null; begin: (ids: readonly string[], rest: boolean, object?: string) => void; // A place on the screen: `on` for one that belongs to it. point: (at: [number, number], on: boolean) => void; box: (rect: Rect4) => void; person: () => void; change: (v: { name?: string; round?: number }) => void; done: () => void; stop: () => void; }
```

The ways to pick: a point, a box, or the person.

## usePicking

```ts
function usePicking(a: { folder: string; doc: EditDoc | null; sel: string | null; now: () => number; onSeek: (ms: number) => void; onStill: () => void; applyOp: (op: EditOp) => Promise<EditDoc | null>;)
```

A click finds what is there, a second one adds a part or takes one away. When the first one has found a card, the second one finds the thing on it that both lie on, and a click beside the card begins anew. The answer to an older click is thrown away. Another block, or playing on, ends the picking. In a scene it says that there is no recording.
