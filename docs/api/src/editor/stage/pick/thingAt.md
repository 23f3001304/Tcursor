# src/editor/stage/pick/thingAt.ts

Finds what is under a press on the preview.

## PictureHit

```ts
export interface PictureHit { id: string | null; camera: boolean; frac: [number, number] | null }
```

`frac` is the spot on the recording, 0 to 1, or `null` off it.

## PicturePress

```ts
export interface PicturePress { hit: PictureHit; aim: [number, number] | null }
```

A hit plus the zoom target under the pointer.

## PictureScene

```ts
export interface PictureScene { texts; captions; capStyle; effects; accent; frame; w; h; t }
```

What is on screen at time `t`, on a canvas of `w` by `h`.

## thingAt

```ts
export function thingAt(s: PictureScene, x: number, y: number): PictureHit
```

In drawing order from the top: text (highest row first), caption, camera, then a mask box. The camera zoom is undone for boxes on the recording, so a box is hit where it is drawn.

### Behaviours

- `says where on the recording an empty press landed, and nothing on the background`
- `finds the text on top, then what is under it`
- `finds the caption only while captions are shown`
- `finds the camera before a blur behind it`
- `follows the zoom, so a small box is hit where it is drawn`
- `prefers the higher of two boxes`
