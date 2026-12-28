# src/editor/timeline/model/blockOps.ts

Turns block changes into edit operations.

## oneOp

```ts
export const oneOp = (ops: EditOp[]): EditOp | null
```

Several operations become one `batch`, so they are one undo step. None gives `null`.

## Change

```ts
export interface Change { from: Block; to: Block }
```

## opsForChanges

```ts
export function opsForChanges(changes: Change[], blocks: readonly Block[], dur: number): EditOp[]
```

Changes that move nothing are dropped. A row is sent only when it changed. Music that was moved no longer goes with the whole video. The two trim ends become one `set_trim` with both values, where `out_ms: 0` means the end of the recording.

## removeOp

```ts
export function removeOp(hit: SelectedClip): EditOp
```

## removeOps

```ts
export const removeOps = (doc: EditDoc, ids: readonly string[]): EditOp | null
```

One operation that removes all of them.

### Behaviours

`blockOps.test.ts`: put back means no edit; rows; each kind's operation; trim; removing several is one step.
