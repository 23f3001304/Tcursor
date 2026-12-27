# src/editor/stage/reel/frames.ts

The export's frame numbers, the same count the engine uses.

## FPS

```ts
export const FPS = 60;
```

## frameOf

```ts
export const frameOf = (outMs: number): number
```

The export frame that shows at `outMs`.

## msOf

```ts
export const msOf = (frame: number): number
```

The first whole millisecond of a frame, so `frameOf(msOf(f)) === f`.
