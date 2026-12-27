# src/shared/brand/sunrise/draw.ts

## Look

```ts
export interface Look { time; energy?; ripple?; hit?; view?; shade?; room?; corner?; layers?; glint?; stars?; halo?; cradle?; lean? }
```

What is not part of the pose: `time` moves the water, `energy` is the pulse while recording, `ripple` the age of a ring around `hit` in seconds (-1 for none), `view` how much larger than the tile the picture is, `lean` shifts the waves by how near they are, `stars` how bright the stars are at night, `halo` how much light the sun throws on the sky (0 while it is only a dot on its way).

## Draw

```ts
export type Draw = (pose: Pose, look: Look) => void
```

## sunrise

```ts
export function sunrise(canvas: HTMLCanvasElement): Draw | null
```

Compiles the shader on `canvas` and returns the function that draws one frame at the canvas's current size. `null` without WebGL2 or when the shader does not link.
