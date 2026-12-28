# src/editor/director/run/useDoing.ts

What a running director is doing.

## MOST

How many lines are kept.

## what

```ts
const what = (line = "")
```

A line without how far it is, so that "Painting, 40 %" and "Painting, 45 %" are the same thing.

## useDoing

```ts
export function useDoing(folder: string): { doing; sketch; running; during }
```

`during(work)` listens while `work` runs; `doing` holds the last lines and `sketch` the pages of the storyboard. A line that comes again, or only with another percentage, takes the place of the one before. Closing the editor ends a run: nobody would see the answer, and it would go on costing the user money.
