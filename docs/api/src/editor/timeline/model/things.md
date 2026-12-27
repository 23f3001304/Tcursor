# src/editor/timeline/model/things.ts

Everything the person can add, and where and how it is added.

## ThingId

```ts
export type ThingId = "zoom" | "text" | EffectKind | "layout" | "camera" | "speed" | "cut" | "look" | "mix"
```

## MadeThing

```ts
export interface MadeThing { id: string; kept: boolean; say: string; still?: string; change: MadeChange }
```

A ready-made effect, or one the person kept. `still` names the picture of it.

## Thing

```ts
export interface Thing { id; name; hint; words; mark; kind; len; layout?; look?; like?; made?; rect?; art?; pic? }
```

`words` are extra search words, `len` the default length. `look` is the key in the catalogue of an effect or a mix, `like` the ready text a free text begins as, `made` the effect somebody made that it brings, and `rect` its box. `art` is the drawing a graphic begins with and `pic` a picture file of it. Those things are made in `lookThings.ts` and `graphicThings.ts`.

## keyOf

```ts
export const keyOf = (t: Thing): string
```

One of a kind for every thing. The `id` is not: all effects have the same.

## Spot

```ts
export interface Spot extends Span { row: number }
```

## THINGS

```ts
export const THINGS: readonly Thing[]
```

Zoom, Text and the four effects. Text is a free text with the usual ready text.

## CAMERA_THINGS

```ts
export const CAMERA_THINGS: readonly Thing[]
```

Layout and camera move.

## PIECES

```ts
export const PIECES: readonly Thing[]
```

Speed up and Cut a piece.

## layoutThing

```ts
export const layoutThing = (layout: LayoutPresetName): Thing
```

A layout card for one preset.

## thingsFor

```ts
export const thingsFor = (hasWebcam: boolean): readonly Thing[]
```

Camera things only with a webcam. `PIECES` are not included.

## thingOf

```ts
export const thingOf = (id: ThingId): Thing
```

Looks in `THINGS` and `CAMERA_THINGS` only, not `PIECES`.

## SHORTEST_NEW

```ts
export const SHORTEST_NEW = 800
```

## startFor

```ts
export const startFor = (t: Thing, playhead: number): number
```

Starts a little before the playhead, so the ramp in is done at the frame the person is looking at.

## probeFor

```ts
export const probeFor = (t: Thing): Block
```

A stand-in block for placement tests and the drag preview.

## spotFor

```ts
export function spotFor(t: Thing, blocks: readonly Block[], dur: number, want: number): Spot | null
```

Effects, texts and layouts keep the time and take a free row. A zoom starts after one that is in the way and shrinks to the gap, or moves to another gap if under 800ms. `null` means no room.

## addOp

```ts
export function addOp(t: Thing, spot: Spot): EditOp
```

The edit that adds this thing there. A new speed change is 2x.

### Behaviours

`things.test.ts`.
