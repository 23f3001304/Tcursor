# src/editor/director/plan/keepPlan.ts

Keeps a director's plan.

## KeepIo

What it needs from the editor.

## keepPlan

```ts
export async function keepPlan(plan: DirectorPlan, off: string[], io: KeepIo): Promise<string[]>
```

Rust repeats the steps on the saved edit and saves once. The edit from before is recorded once, so everything the AI did is one step to undo. If it fails, nothing is recorded.

## lostWords

The message when steps no longer fit.
