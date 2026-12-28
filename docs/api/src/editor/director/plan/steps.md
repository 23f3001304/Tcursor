# src/editor/director/plan/steps.ts

Turns the steps of a director's plan into the rows of the plan card.

## LOOKS

The glyph of each kind of block, and its kind on the timeline.

## RARE

The kinds in the order in which they may give a step its glyph. An effect says more about a step than the cut that goes with it.

## hint

The preview of one block on the timeline, on its row. Its id is `hintId` of the block it changes.

## endOf

Music for the whole video comes without an end. The timeline draws it up to the last picture (`useLine.md`).

## markOf

The glyph of a step.

## rowsOfPlan

```ts
export const rowsOfPlan: (plan: DirectorPlan) => PlanRow[]
```

One row for each step. `ops` stays empty: a director's plan is kept in Rust (`keepPlan.md`), where its steps can be repeated on an edit that has changed since.
