# src/editor/inspectors/time/timeModel.ts

The numbers of the cut, speed and clip pages.

## SPEEDS

The four speeds on the cards.

## snapFactor

```ts
export function snapFactor(v: number): number
```

A dragged speed, moved to 0.5, 1, 1.5, 2, 4 or 8 when it is within 0.08 of it.

## timesText

A speed as text, such as `1.25×`.

## totalMs

The length of several spans together.

## LONGEST_BLEND_MS

`2000`. The longest blend the core takes.

## blendCeiling

```ts
export function blendCeiling(map: TimeMap, i: number): number
```

The longest blend into clip `i`: half the shorter of the two clips as they play, at most two seconds. It mirrors `clamp_transition` in `src-tauri/src/edit/ops/clipops.rs`, so the slider never offers a value that would be cut down.

## playsAt

```ts
export function playsAt(map: TimeMap, i: number): [number, number]
```

When clip `i` starts and ends in the finished video.
