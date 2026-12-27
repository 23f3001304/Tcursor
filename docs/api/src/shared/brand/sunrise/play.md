# src/shared/brand/sunrise/play.ts

## Scene

```ts
export type Scene = "opening" | "idle" | "recording" | "progress"
```

## Frame

```ts
export interface Frame { room: Point; corner: number; view: number; tilt: number; lift: number[]; trough?: number }
```

For a window that is the logo: the tile grows into a rounded rectangle of `room` while `Setting.view` eases to `view`. `lift` moves each wave, `trough` is where the water lies level under the sun.

## Setting

```ts
export interface Setting { view?; still?; home?; opensTo?; frame?; glint? }
```

`still` draws one picture for each `show` and never moves.

## Player

```ts
export interface Player { show; hop; nudge; lean; leave; stop }
```

- `show(scene, done)` changes the scene. `done` is the share for `progress`.
- `hop` jumps once, `nudge` knocks the sun and rings the water.
- `lean` shifts the waves, for depth that follows the pointer.
- `leave` plays the opening backwards, until the window is the recorder pill again.
- `stop` ends the loop and lets go of the WebGL context.

## grownAt

```ts
export function grownAt(t: number): number
```

How far the tile has grown into the frame, `t` seconds into the opening.

## fit

```ts
export function fit(pose: Pose, frame: Frame | undefined, grown?: number): Pose
```

The pose inside a frame. The squeeze of the jelly calms down as the tile grows, so a window does not wobble at its edges.

## play

```ts
export function play(canvas: HTMLCanvasElement, setting?: Setting): Player | null
```

Runs the logo on `canvas` at up to 60 frames a second. `null` without WebGL2.
