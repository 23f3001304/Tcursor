# src/editor/timeline/model/lookThings.ts

The effects of the catalogue, the ready-made ones and the kept ones as things to add (`things.ts`).

## boxAround

```ts
export function boxAround([x, y]: readonly [number, number], size = 1): Rect4
```

A box around a point, pushed back inside the picture.

## lookThing

```ts
export const lookThing = (e: LookEntry, rect?: Rect4): Thing
```

## textThing

```ts
export const textThing = (r: MotionRecipe): Thing
```

A free text that begins as a ready text, for as long as that was made for. Its `hint` is its group (`TEXT_GROUPS`) and its sentence is searched.

## readyThing

```ts
export const readyThing = (r: Ready): Thing
```

A ready-made effect. Its `look` is the place it works on, or a free text for one that works on words, and its `hint` is its group. Only its name is sent, the engine knows the rest.

## keptThing

```ts
export function keptThing(own: OwnEffect): Thing
```

One the person kept, sent whole. One that works on words and did not begin with a ready-made one brings the usual text.

## mixMs

```ts
export function mixMs(m: LookMix): number
```

As long as its longest part. A change-over in it does not count: it only takes its own short time at the start.

## mixThing

```ts
export const mixThing = (m: LookMix): Thing
```

## wantsWords

```ts
export const wantsWords = (t: Thing): boolean
```

Whether the keyboard should go to its words after it was added: a free text, effects with a words setting, and ready-made graphics with a text of their own.

## TEXT_THINGS

```ts
export const TEXT_THINGS: readonly Thing[]
```

Every ready text.

## READY_THINGS

```ts
export const READY_THINGS: readonly Thing[]
```

## EVERY_LOOK

```ts
export const EVERY_LOOK: readonly Thing[]
```

All of them in the order they are searched: the ready-made ones, the texts, the catalogue and the mixes.

## LOOK_THINGS

```ts
export const LOOK_THINGS: readonly Thing[]
```

Every effect but the free text and the graphic, which are added through a ready one.

## MIX_THINGS

```ts
export const MIX_THINGS: readonly Thing[]
```

### Behaviours

`lookThings.test.ts`.
