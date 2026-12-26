# src/editor/shell/side/slabPath.ts

The geometry and the spring of the sidebar's glass shape.

## Lead

```ts
export interface Lead { at: number; v: number }
```

The position and speed of one edge of the tab.

## springTo

```ts
export function springTo(s: Lead, to: number, stiffness: number, dt: number): Lead
```

One small step of a damped spring towards `to`, with a little overshoot.

## slabPath

```ts
export function slabPath(w: number, h: number, railW: number, top: number, bottom: number): string
```

The SVG path: the page panel plus the tab between `top` and `bottom` (at least 34 px). When there is no room for a panel, only the tab.
