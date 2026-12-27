# src/editor/hooks/stage/engine/useEnginePicture.ts

One answer to "does the engine have a picture for this moment": the playing pictures from `useReel` and the paused frame from `useExactFrame`.

## EnginePicture

```ts
export type EnginePicture = (play: boolean, outMs: number) => CanvasImageSource | null
```

The engine's own picture for this moment, or `null` when the stage has to draw one.

## lookOn

```ts
export const lookOn = (looks: readonly Look[], outMs: number): boolean
```

Whether an effect of the catalogue is on at `outMs`. The stage cannot draw those itself.

## useEnginePicture

```ts
export function useEnginePicture(a: { folder, playing, outMs, draft, looks, dirtyRef, deps }):
  { pictureRef: RefObject<EnginePicture>; rolling: boolean }
```

`draft` means something is being dragged that the saved project does not know yet. Then there is no engine picture. `deps` are what changes the picture; each change counts an edit generation. `rolling` says the video can start (see `useReel`).

While playing, `pictureRef` asks the player for the newest picture. While a look is on, the last one is kept rather than showing nothing, because the stage cannot draw the look. While paused it takes the exact picture of this frame from the player if it has it, else the held exact frame, and an older held frame only while a look is on.

### Used by

- `src/editor/stage/useStageEngine.ts`.
