# src/shared/brand/sunrise/draw.ts

## Look

```ts
export interface Look { time; energy?; ripple?; hit?; view?; shade?; room?; corner?; layers?; glint?; stars?; halo?; cradle?; lean?; band? }
```

What is not part of the pose: `time` moves the water, `energy` is the pulse while recording, `ripple` the age of a ring around `hit` in seconds (-1 for none), `view` how much larger than the tile the picture is, `lean` shifts the waves by how near they are, `stars` how bright the stars are at night, `halo` how much light the sun throws on the sky (0 while it is only a dot on its way), `band` the part of the height that is drawn, from the bottom up in shares of it. The rest stays empty and costs nothing.

## Draw

```ts
export type Draw = (pose: Pose, look: Look) => void
```

## sunrise

```ts
export function sunrise(canvas: HTMLCanvasElement, keep = true): Draw | null
```

Compiles the shader on `canvas` and returns the function that draws one frame at the canvas's current size. `null` without WebGL2 or when the shader does not link. `keep` holds the last frame in the canvas so it can be read back. A phone draws faster without it.
