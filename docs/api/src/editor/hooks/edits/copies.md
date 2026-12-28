# src/editor/hooks/edits/copies.ts

Works out where copies go, and which ids an edit created.

## newIds

```ts
export function newIds(before: EditDoc, after: EditDoc): string[]
```

The ids in `after` that were not in `before`, over every list of items. The backend makes the ids, so this is how the editor learns what it added.

## copiesOf

```ts
export function copiesOf(blocks: readonly Block[], ids: readonly string[], dur: number): CopyAt[]
```

Each copy goes into the nearest free place from the end of its original, counting the copies already planned so two do not land on each other. A camera point goes 1 second later. Kinds in `NO_COPY` (speed, caption, clip, cut, trim, music) are skipped. A thing with no room is left out. Layered kinds keep their row.

### Behaviours

`makeEdits.test.ts`: a copy goes in the next free place; two copies do not overlap.
