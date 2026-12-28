# src/editor/timeline/model/rows.ts

Which row a block gets when the rows follow from the times.

## overlaps

```ts
export function overlaps(a: Span, all: readonly Span[]): boolean
```

Whether a span shares a moment with one of the others.

## packRows

```ts
export function packRows(blocks: Block[]): Block[]
```

Moves a block down to the first row where nothing is in its way.

## restack

```ts
export function restack(blocks: readonly Block[]): Block[]
```

Packs layout rows again from 0. Layout rows are not saved, they follow from the times.
