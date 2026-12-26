# src/editor/timeline/engine/pointer/drag.ts

The arithmetic of moving and resizing blocks, with no canvas.

## DragSpace

```ts
export interface DragSpace { blocks: readonly Block[]; marks: readonly number[]; near: number; dur: number }
```

`near` is the snap distance in ms. 0 turns snapping off.

## Dragged

```ts
export interface Dragged { moved: Block[]; guide: number | null; tip: string }
```

## marksFor

```ts
export function marksFor(blocks: readonly Block[], held: ReadonlySet<string>, extra: readonly number[], dur: number): number[]
```

Snap marks: both ends, the extras, and the edges of blocks that are not held.

## dragTo

```ts
export function dragTo(q: DragSpace, from: readonly Block[], lead: Block, want: number, row: number): Dragged
```

- One zoom, effect, text or layout goes exactly where held, on another row if the one under the pointer is taken.
- One of another kind takes the nearest free place, or stays.
- Several move together and stop when the first meets something.
- A camera point only stays inside the video.

The guide shows only if the snap survived these limits.

## dragEdge

```ts
export function dragEdge(q: DragSpace, lead: Block, side: "l" | "r", want: number): Dragged
```

An edge stops at its neighbour and at a minimum length. A block that already overlaps is not shrunk by being touched. The trim ends keep at least 500ms of video between them.

## clipUnder

```ts
export function clipUnder(blocks: readonly Block[], held: string, t: number): Block | null
```

The other clip at `t`, for reordering.

### Behaviours

`drag.test.ts`: snapping, row choice, both ends of the video, captions and cuts, group moves, camera points, edge limits, trim ends and clip order.
