# src/editor/inspectors/parts/item.ts

What every page of a picked thing shares.

## Apply

```ts
export type Apply = (op: EditOp) => Promise<EditDoc | null>
```

Sends an op and returns the document after it.

## ItemProps

```ts
export interface ItemProps { ids: readonly string[]; room: Span | null; onApply: Apply }
```

The props `ItemPage` gives to every page, explained in `shell/side/ItemPage.md`.

## PatchOf

```ts
export type PatchOf<K extends EditOp["op"]>
```

The fields of an update op without its name and id, all optional.

## choice

```ts
export const choice = <T>(ids, now: T, send: (v: T) => void) => (v: T) => void
```

An `onChange` that skips a click on the option that is already lit, which would otherwise add an empty undo step. With several things picked it always sends, because the lit option is only the first one's.

## pct

A number as a whole percentage.

## applyEach

```ts
export function applyEach(ids, onApply: Apply, make: (id: string) => EditOp[]): void
```

Builds ops for every id and sends them as one op or one batch, which is one undo step. For the ops `fanOut` leaves alone.
