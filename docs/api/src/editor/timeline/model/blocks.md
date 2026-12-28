# src/editor/timeline/model/blocks.ts

The timeline's view of the edit document: every item as a block on a track and row.

## TrackId

```ts
export type TrackId = "film" | "mic" | "system" | "zoom" | "caption" | "layout" | "camera" | "effect"
```

## BlockKind

```ts
export type BlockKind = "zoom" | "caption" | "layout" | "cam" | "fx" | "look" | "text" | "cut" | "speed" | "clip" | "trim"
```

## Span

```ts
export interface Span { s: number; e: number }
```

Start and end in ms.

## Block

```ts
export interface Block extends Span { id; kind; track; row; label; hint; rampIn; rampOut; mark?; covered? }
```

`rampIn` and `rampOut` are the ms the item takes to come and go. `mark` is the icon at its start. `covered` means another change-over hides it all the time it is there.

## TRIM_IN

```ts
export const TRIM_IN = "trim-in"
```

The id of the block covering what is trimmed off the start.

## TRIM_OUT

```ts
export const TRIM_OUT = "trim-out"
```

The same for the end.

## TRACK_OF

```ts
export const TRACK_OF: Record<BlockKind, TrackId>
```

## LAYERED

```ts
export const LAYERED: ReadonlySet<BlockKind>
```

Kinds whose row is saved in the document (`layer`): zoom, effects and text.

## NO_COPY

```ts
export const NO_COPY: ReadonlySet<string>
```

Kinds that cannot be duplicated: speed, caption, clip, cut and trim.

## isPoint

```ts
export const isPoint = (b: Block): boolean
```

True for a camera move, which has a time but no length.

## seenAt

```ts
export function seenAt(b: Block, wanted: number, now: number): number | null
```

Where to move the playhead so a clicked block is visible. It avoids the ramps, where the effect is still partial. `null` for cuts, trim ends, or when already inside.

## overlaps

```ts
export function overlaps(a: Span, all: readonly Span[]): boolean
```

## restack

```ts
export function restack(blocks: readonly Block[]): Block[]
```

Packs layout rows again from 0. Layout rows are not saved, they follow from the times.

## lookRamp

```ts
export function lookRamp(key: string, len: number): number
```

How far into an effect of the catalogue the playhead goes when it was added. A change-over is best seen in its middle.

## blocksOf

```ts
export function blocksOf(doc: EditDoc, dur: number): Block[]
```

The film is either clips or the two trim blocks. A block that would hide another on its row is moved to the next row. Effects and texts share the effect track. An effect that is on for the whole video has no block. An effect that somebody made has the name they gave it. A free text is named by its first line, and its ramps are the time it needs to come in and to leave. Effects run together, but a change-over that is hidden by another one says "Covered by Melt", or "Partly covered by Melt".

A clip without a recording has `scene`, which gives it a tile, a page and longer edges of its own.

## hintId

```ts
export const hintId = (id: string): string
```

The id of the hint that stands for a change to this block.

## overBlocks

```ts
export const overBlocks = (hints: readonly Block[], blocks: readonly Block[]): Block[]
```

Takes the name off a hint that lies over the block it changes, so the two names are not drawn on top of each other.

### Behaviours

`blocks.test.ts`: trim handles, clip numbering, row packing and `seenAt`. `lookBlocks.test.ts`: the effects of the catalogue.
