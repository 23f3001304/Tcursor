# src/editor/timeline/engine/view/viewport.ts

Which part of time is on screen, and the vertical scroll.

## TAIL

```ts
export const TAIL = 16
```

Space after the end of the video, in px.

## Viewport

```ts
export class Viewport {
  resize(w: number, h: number, dur: number): void
  x(t: number): number
  t(x: number): number
  time(x: number): number
  zoomTo(scale: number, t: number, px?: number): void
  zoomToShare(share: number, t: number): void
  reveal(s: number, e: number, share: number): void
  bringIn(t: number): void
  scrollTo(at: number): void
  slideBy(px: number): void
  rollTo(y: number): void
  rollIn(y: number, h: number): void
  hold(): void
  throwBy(vx: number, vy: number): void
  step(dt: number): { moved: boolean; view: boolean }
  follow(t: number): boolean
}
```

`at` and `scale` (px per ms) are what is shown; `toAt` and `toScale` are the target that `step` eases to. Zoom runs from the whole recording (`least`) to at least six times that. `zoomTo` keeps `t` at the pixel `px`, or the centre when off screen. `follow` turns the page when the playhead nears the right edge. `time` is `t` clamped to the video.

### Behaviours

`viewport.test.ts`: fitted at start, zoom holds the pointer spot, scroll limits, short clips, vertical scroll, resize, throw and follow.
