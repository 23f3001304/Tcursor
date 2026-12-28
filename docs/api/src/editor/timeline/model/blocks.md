# src/editor/timeline/model/blocks.ts

The timeline's view of the edit document: every item as a block on a track and row.

## TrackId

```ts
export type TrackId = "film" | "mic" | "system" | "sound" | "music" | "zoom" | "caption" | "layout" | "camera" | "effect"
```

## BlockKind

```ts
export type BlockKind = "zoom" | "caption" | "layout" | "cam" | "fx" | "look" | "text" | "sound" | "music" | "cut" | "speed" | "clip" | "trim"
```

## Span

```ts
export interface Span { s: number; e: number }
```

Start and end in ms.

## Block

```ts
export interface Block extends Span { id; kind; track; row; label; hint; rampIn; rampOut; mark?; covered?; muted?; loud? }
```

`rampIn` and `rampOut` are the ms the item takes to come and go. `mark` is the icon at its start. `covered` means another change-over hides it all the time it is there. `loud` is the volume of an added sound, 1 as it was made.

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

Kinds whose row is saved in the document (`layer`): zoom, effects, text and sounds.

## NO_COPY

```ts
export const NO_COPY: ReadonlySet<string>
```

Kinds that cannot be duplicated: speed, caption, clip, cut, trim and music.

## leastWide

```ts
export const leastWide = (b: Block): number
```

The least width of a block on the screen. A click lasts a tenth of a second, and one still has to see it and take hold of it.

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

## blocksOf

```ts
export function blocksOf(doc: EditDoc, dur: number): Block[]
```

The film is either clips or the two trim blocks. A block that would hide another on its row is moved to the next row. Effects and texts share the effect track (`lookBlock.md`). An effect that is on for the whole video has no block, but music that is has one from the first picture to the last. Sounds and music have a track each.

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

`blocks.test.ts`: trim handles, clip numbering, row packing and `seenAt`. `lookBlocks.test.ts`: the effects of the catalogue. `sounds.test.ts`: sounds and music.
