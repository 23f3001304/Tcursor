# src/shared/brand/sunrise/poses.ts

Where everything stands at a moment. Pure functions of time, so a frame can be drawn, tested or played backwards.

## Pose

```ts
export interface Pose { sun; sunR; turn; stretch; loose; skin; jelly; morph; grown; tilt; wob; dawn; flow; cols; rise; splash; splashAt; beat }
```

`dawn` runs from 0 (night) to 1 (day), `rise` lifts each of the six waves, `splash` is the age of the splash in seconds (-1 for none), `loose` lets the sun cover the edge of the tile.

## Home

```ts
export interface Home { x: number; y: number; r: number; from?: number }
```

Where the risen sun stands. `from` is its height at 0 percent; without it the sun starts under the horizon.

## OPENING

Length of the opening in seconds.

## HOP

Length of a hop in seconds.

## RIPPLES

When the opening sends a ring over the water: at the splash and when the sun comes up.

## rest

```ts
export function rest(home?: Home): Pose
```

The icon.

## progress

```ts
export function progress(done: number, home?: Home): Pose
```

The sun at a share from 0 to 1. `progress(1)` is `rest()`.

## hop

```ts
export function hop(t: number, home?: Home): Pose
```

One jump with a splash. It starts and ends at `rest`, and never leaves the picture at the top.

## opening

```ts
export function opening(t: number, home?: Home, day?: number): Pose
```

The recorder pill pops in, its dot crouches and leaps out, the pill becomes the tile, the level bars become the sea, the dot dives and rises as the sun. `day` is the time of day it ends at.
