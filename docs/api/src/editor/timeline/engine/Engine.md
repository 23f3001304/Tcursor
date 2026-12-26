# src/editor/timeline/engine/Engine.ts

The timeline's canvas: it holds the state, runs the frame loop and draws. React only feeds it.

## Engine

```ts
export class Engine implements Scene {
  constructor(el: HTMLCanvasElement, time: () => number, on: EngineEvents)
  set(patch: Partial<EngineState>): void
  workIn(id: TrackId | null, after?: number): void
  commit(changes: Change[]): Promise<void>
  show(span: Span): void
  scan(): void
  bounds(ids: ReadonlySet<string>): Box | null
  wake(): void
  destroy(): void
}
```

- It draws only when woken, and keeps going while something still moves.
- **A resize draws at once.** Setting a canvas size empties it, so waiting for the next frame would show a blank timeline.
- `blocks` are the state's blocks with unconfirmed moves on top (`Moves`), so a dropped block does not jump back while the edit is saved.
- Picking a new thing makes its track the working one after a short wait, so a double click is not disturbed by rows changing size.
- `show` brings a block into view, and zooms in when it would be too thin to see.
- `scan` runs the light sweep for AI changes, unless reduced motion is on.

### Behaviours

`Engine.test.ts`: draws in the same step as a resize; a length change does not empty the canvas; the playhead goes to a clicked block but not while the video plays.
