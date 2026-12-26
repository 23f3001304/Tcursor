# src/editor/stage/cursor/cursorTrail.ts

The streak behind a moving pointer, a port of Rust `export/cursor/draw/trail.rs`. `cursorTrail.test.ts` holds the same six cases as `trail_tests.rs`; a change to one side goes into the other in the same edit.

The trail used to be the last six frames, drawn as six copies. It was therefore twice as long at 30 frames a second as at 60, and a fast pointer left a row of separate pointers. It is now measured in time and drawn as one stroke.

## TRAIL_MS

```ts
export const TRAIL_MS = 100;
```

How far back the streak reaches, in output milliseconds.

`MOST` (40) limits the copies in one streak, `STRENGTH` (0.5) is its darkness next to the pointer, and `GIRTH` (0.6) is how wide a pointer is as a share of its height.

## Trail

```ts
export type Trail = { ms: number; x: number; y: number }[];
```

Where the pointer was drawn, in canvas pixels, the oldest first. A plain array that is changed in place: `useStageEngine` keeps it in a ref, the loop empties it (`length = 0`) and the pointer's draw adds to it.

## reach

```ts
export function reach(trail: Trail, ms: number, [x, y]: [number, number]): void
```

Adds where the pointer is at output time `ms`. Spots at or after `ms` go first, so drawing the same moment twice, or stepping back, leaves no spot from the future. Spots older than `TRAIL_MS` go too, except the newest of them: the stroke needs it to know where the tenth of a second begins.

## smear

```ts
export function smear(trail: Trail, sizePx: number, blur: number): { x: number; y: number; alpha: number }[]
```

The copies that draw the streak, the oldest first, for a pointer `sizePx` high (before the click dip) and the Motion blur setting `blur`. Empty for a blur of 0 and for a pointer that rests.

It walks back along the path in steps of `gap`: 8% of the pointer's height, at least 1.5 px, and never more than `MOST` steps for the whole path. The copies sit so close that they read as one stroke. Each one's alpha is `1 - (1 - dark) ^ share`, where `share` is how much of a pointer's width one step covers, so together they reach the same darkness at any spacing; `dark` fades with age and is gone after `TRAIL_MS`.

### Used by

- `src/editor/stage/cursor/cursorPreview.ts` - `drawCursorSprite`, for the solid and the glass pointer.
