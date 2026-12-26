# src/editor/director/plan/rows.ts

Turns what the AI or the tidy pass found into the rows of a plan the user can keep or skip.

## Rect

```ts
export type Rect = [number, number, number, number];
```

An area of the picture to outline.

## PlanRow

```ts
export interface PlanRow { id: string; name: string; more: string; mark: Mark; ops: EditOp[]; blocks: Block[]; at: number; rect: Rect | null }
```

One line of the plan: the edits it would make, the blocks previewed on the timeline, the time to look at and the area to outline.

## hintBlock

```ts
export const hintBlock: (kind: BlockKind, id: string, span: Span, label?: string) => Block
```

A timeline block that exists only as a preview.

## rowsOfRun

```ts
export function rowsOfRun({ proposals }: AiRun): PlanRow[]
```

Up to five proposals get one row each. With more, proposals of one kind share a row ("4 zooms"), so the list stays short. A shared row has no outline. Trims, removals and changes have no preview block.

## tidyRows

```ts
export function tidyRows(zooms: readonly Zoom[], quiet: readonly Span[]): PlanRow[]
```

At most two rows: the zooms at the clicks, and the quiet parts to cut with how much shorter the video gets.

## kept

```ts
export const kept: (rows: readonly PlanRow[], skipped: ReadonlySet<string>) => PlanRow[]
```

The rows that are not switched off.

## selectedFor

```ts
export const selectedFor: (doc: EditDoc, picks: readonly string[]) => string[]
```

The picked ids as sent to the AI. A caption id is prefixed with `caption:`.
