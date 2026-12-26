# src/editor/director/plan/applyOps.ts

Sends every op of an accepted plan as one undo step. No React and no IPC of its own, so it is tested with a fake `applyOp` (`applyOps.test.ts`).

## ApplyIo

```ts
export interface ApplyIo {
  record: (d: EditDoc) => void;
  applyOp: (op: EditOp) => Promise<EditDoc>;
  setDoc: (d: EditDoc) => void;
  docRef: { current: EditDoc | null };
}
```

The undo `record`, the raw edit call, the doc setter and the live doc ref.

## applyOps

```ts
export async function applyOps(ops: readonly EditOp[], io: ApplyIo): Promise<number>
```

Records the current doc once, then applies the ops in order, setting the doc and the ref after each. Returns how many landed. It returns 0 and records nothing when there are no ops or no doc.

An op whose `id` is `AI_NEW_ID` refers to the item the previous real op made, and gets that id. It is skipped when nothing was made.

`usePlan`'s `keep()` calls this inside one queued job.
