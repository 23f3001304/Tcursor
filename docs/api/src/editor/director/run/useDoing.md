# src/editor/director/run/useDoing.ts

What a running director is doing.

## MOST

How many lines are kept.

## useDoing

```ts
export function useDoing(folder: string): { doing; running; during }
```

`during(work)` listens while `work` runs; `doing` holds the last lines. A line that comes twice in a row is shown once. Closing the editor ends a run: nobody would see the answer, and it would go on costing the user money.
