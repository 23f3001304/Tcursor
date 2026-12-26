# src/editor/shell/settings/ZoomFields.tsx

The zoom rows of the project settings. A zoom already on the timeline is edited on its own page; these are what new ones start from, and how the picture follows the cursor.

## clicksChoice

```ts
export const clicksChoice = (clicks: number) => "1" | "2" | "3"
```

The stored click count as a choice. Three stays three: an earlier version was a switch and turned a project's 3 into 2 when touched.

## speedPct

```ts
export const speedPct = (smoothness: number) => number
```

`ZoomSettings.smoothness` (0.04 to 0.3, the spring that follows the cursor) as 0 to 100. A higher value catches up sooner, so the row is called Speed.

## speedOf

```ts
export const speedOf = (pct: number) => number
```

The way back. Every whole percent survives the round trip.

## ZoomFields

```tsx
export function ZoomFields({ zoom, set }: { zoom: ZoomSettings; set: (patch: Partial<ZoomSettings>) => void }): JSX.Element
```

The rows always in view: "Zoom at my clicks when a recording opens" (`auto_apply`, off by default) and the zoom amount (`target_scale`).

## ZoomTuning

```tsx
export function ZoomTuning({ zoom, set }): JSX.Element
```

The rows under Fine-tune: how many clicks start a zoom (`clicks`), how long it stays (`hold_ms`) and whether it stays while typing (`smart_hold`); the follow speed and `camera_smoothing_ms`; and whether the camera shrinks while zoomed (`camera_shrink`, `camera_shrink_min`).

`enabled` and `smart_follow` have no row: nothing reads them any more.
