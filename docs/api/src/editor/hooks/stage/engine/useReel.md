# src/editor/hooks/stage/engine/useReel.ts

Owns the `Player` of the playing pictures and decides when to start a run.

## PREROLL_MS

```ts
export const PREROLL_MS = 320;
```

While paused, how long the playhead rests before a run is started ahead of the next Play.

## HOLD_MS

```ts
export const HOLD_MS = 900;
```

The longest Play waits for the first picture.

## APART_MS

```ts
export const APART_MS = 150;
```

While playing, runs are started at least this far apart, so dragging a slider does not start one per step.

## PORT

```ts
const PORT: ReelPort<ImageBitmap>
```

The player's link to the engine: `playOpen`, `playNext`, `playStop` and JPEG decoding.

## nextRun

```ts
const nextRun = () => number
```

The next run id. It is always higher than the one before, also after a reload, because the engine turns down a run older than the one it has.

## useReel

```ts
export function useReel(a: { folder, playing, outMs, draft, needed, editGen, dirtyRef }):
  { player: Player<ImageBitmap>; rolling: boolean }
```

Starts a run when the current one does not cover this frame and edit: at once while playing, after `PREROLL_MS` while paused. A paused playhead that moves within the current run only tells the player where it is now. Each arriving picture marks the canvas dirty. `rolling` is true while playing, except that with `needed` (the stage cannot draw this itself) it waits for the first picture, at most `HOLD_MS`. The player is closed when the folder changes or on unmount.

### Used by

- `useEnginePicture.ts`.
