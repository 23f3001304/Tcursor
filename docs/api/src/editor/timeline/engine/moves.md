# src/editor/timeline/engine/moves.ts

Positions shown before the edit has been saved.

## Moves

```ts
export class Moves {
  over(blocks: readonly Block[]): readonly Block[]
  hint(blocks: readonly Block[]): void
  ask(blocks: readonly Block[]): number
  settle(ask?: number): void
}
```

`hint` is a drag in progress. `ask` is a sent edit and returns its number. `settle(n)` removes only that edit's blocks, so an older reply cannot undo a newer move. `settle()` removes the drag hints. Layout rows are restacked when a layout moves.

### Used by

- `Engine.ts`.
