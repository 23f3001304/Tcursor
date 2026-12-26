# src/editor/timeline/engine/view/shelf.ts

Animates the heights of the tracks.

## Shelf

```ts
export class Shelf {
  shown: TrackLayout
  goal: TrackLayout
  plan(blocks: readonly Block[], ids: readonly TrackId[], fit: Fit, how: { held: boolean; still: boolean }): void
  aim(goal: TrackLayout, atOnce: boolean): void
  step(dt: number): boolean
}
```

During a drag the layout is kept still, unless a track or row is missing or the room changed, so rows do not move under the pointer. A change of room is applied at once.

### Behaviours

`shelf.test.ts`: glides to a new shape and stops exactly; goes at once when asked.
