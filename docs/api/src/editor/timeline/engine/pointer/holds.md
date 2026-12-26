# src/editor/timeline/engine/pointer/holds.ts

What happens while the pointer is held down.

## Base

```ts
export interface Base { x: number; y: number; t0: number; v0: number; moved: boolean }
```

Where the press was, on screen and in timeline units.

## Hold

```ts
export type Hold = Base & ({ kind: "seek" } | { kind: "pan" } | { kind: "box" } | { kind: "move" | "l" | "r" } | { kind: "order" })
```

The current gesture. Each kind carries its own data.

## topOf

```ts
export const topOf = (line: Engine, track: TrackId, row: number): number
```

A row's top on screen.

## rowUnder

```ts
export function rowUnder(line: Engine, b: Block, y: number): number
```

The row under the pointer for layered kinds. Other kinds keep their row.

## spaceOf

```ts
export function spaceOf(line: Engine, held: ReadonlySet<string>): DragSpace
```

Snap marks include the playhead, and clicks only when zoomed in enough to see them. Snap reach is 6px.

## dragHold

```ts
export function dragHold(line: Engine, h: Hold, p: { x: number; y: number }): void
```

Applies pointer movement. A press counts as a drag after 3px. Seeking works at once.

## show

```ts
export function show(line: Engine, h: Base & { lead: Block }): void
```

Seeks into a clicked block (`seenAt`), keeping the clicked time where it can. Does nothing while the video plays.

## edgeRoll

```ts
export function edgeRoll(line: Engine, h: Hold, p: { x: number; y: number }, dt: number): boolean
```

Scrolls while a drag is held near an edge. Returns whether the view moved, so the caller can reapply the drag.
