# src/hud/window/morph.ts

Changes the height of the recorder: the glass glides, the window around it changes once.

## GLIDE

```ts
export const GLIDE: { duration: number; ease: readonly [number, number, number, number] }
```

The one movement of the recorder, 360 ms. `.hud` in `hud.css` rounds its corners in the same time.

## Span

```ts
export interface Span { at: number; size: number }
```

A stretch along one side: where it starts and how long it is.

## inside

```ts
export function inside(want: Span, area: Span): number
```

Where `want` has to start to lie within `area`. When it is too long, its start wins, so the head of the card stays reachable.

## keepHidden

```ts
export const keepHidden: () => Promise<void>
```

Says again that this window must not be in recordings (`setCapturable(false)`). Windows has been seen to forget it after a resize. A failure is left to the log in Rust.

## resizeWindow

```ts
export const resizeWindow: (height: number) => Promise<void>
```

Gives the window the width of the card and this height, then `keepHidden`.

## morph

```ts
export async function morph(glass: MotionValue<number>, to: number): Promise<void>
```

- Growing: the window gets its new height first, then the glass glides into it. Shrinking: the glass glides first, then
  the window is cut. So the window only changes where it is transparent, and only once.
- If the window would leave the free area of its monitor, for example the card coming back from a pill at the bottom of
  the screen, it moves up in step with the glass, just enough to fit.
- A newer call ends an older one and goes on from the height the glass has at that moment.
- Reduced motion goes straight to the end.

Tests: `glide.test.ts` (one change of size on each way, never smaller than the glass, the way back into the screen).

### Used by

- `src/hud/window/useHudWindow.ts`.
