# src/editor/inspectors/zoom/movement.ts

The three movements of a zoom. A movement is a curve for both ends and two times, written together, because a calm curve that takes 0.2 s does not look calm. The timeline's right-click menu offers the same list.

## Pace

`"calm" | "smooth" | "snappy"`.

## Movement

```ts
export interface Movement { value: Pace; label; title; curve; inMs; outMs }
```

`curve` is the id of a preset in `motion/presets.ts`.

## MOVEMENTS

| label | curve | in | out |
|---|---|---|---|
| Calm | `cinematic` | 0.90 s | 1.10 s |
| Smooth | `soft` | 0.35 s | 0.45 s |
| Snappy | `snappy` | 0.18 s | 0.22 s |

## movementOf

```ts
export function movementOf(z: Zoom): Pace | null
```

The movement a zoom has. The curve must match and both times must be within 1.7 times of the movement's own, so a small change in Fine-tune keeps the card lit. The times of zooms made by older versions (0.5 and 0.6 s) still read as Smooth.

## movementPatch

```ts
export function movementPatch(pace: Pace): PatchOf<"update_zoom">
```

The four fields a movement writes.

## movementPath

```ts
export function movementPath(m: Movement): string
```

The line on a card, in a box of 60 by 38: the curve over its own time, then flat to the end.
