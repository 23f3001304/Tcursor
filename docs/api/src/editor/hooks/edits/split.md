# src/editor/hooks/edits/split.ts

Splits one block in two at the playhead.

## SPLITS

```ts
export const SPLITS: ReadonlySet<BlockKind>
```

The kinds that can be split. A sound of half a second cannot, but music can.

## splitThing

```ts
export async function splitThing(
  b: Block, t: number, run: (op: EditOp | null) => Promise<EditDoc | null>,
): Promise<void>
```

A caption has its own split operation, which shares out the words. Kinds that are not in `SPLITS` are left alone.

Other kinds are done with three edits: shrink the block to the longer part, duplicate it, then give the copy the length of the other part. The longer part is the one shrunk to because a copy starts with the length of what it was copied from.

### Behaviours

`makeEdits.test.ts`: two parts meet at the playhead, near either end.
