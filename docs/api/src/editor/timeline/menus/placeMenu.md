# src/editor/timeline/menus/placeMenu.tsx

The right click menu of an empty place on the timeline.

## placeMenu

```tsx
export function placeMenu(p: ShellProps, track: TrackId | null, t: number, at: MenuPoint): MenuSpec
```

Each track offers what belongs to it. No track means the film. On the film: add, an effect, a graphic, change over when a join is near, split, cut or speed up, and start or end the video at this time (only when the film is not split into clips). Near a quiet part (within 300ms) cut and speed use that part; otherwise 4 seconds from `t`.

"Add a scene here" puts four seconds without a recording in front of the place.
