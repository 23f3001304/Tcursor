# src/editor/inspectors/made/formulas/model/useDraft.ts

What is being written in the fold.

## Draft

```ts
export interface Draft { body: Body; wrong: Wrong | null; edit: (next: Body, at: Slot, atOnce?: boolean) => void }
```

## useDraft

```ts
export function useDraft(made: Made, send: (change: MadeChange) => Promise<unknown>): Draft
```

Checked as a whole by the engine (`madeTry`) while somebody types, and only kept once all of it makes sense: one formula often needs a change in another, so they cannot be kept one by one. A change from elsewhere, an undo for example, takes the place of what was being written.
