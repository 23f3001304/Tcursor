# src/editor/stage/transport/screenEvents.ts

What the hidden video of the recording tells the stage.

## screenEvents

```ts
export function screenEvents(p: Pick<StageProps, "map" | "onDuration">, refs: Refs): { onScreenLoadedMetadata: (e: FilmEvent) => void; onScreenEnded: (e: FilmEvent) => void }
```

Two handlers for `StageMedia`. When the length is known it is passed on, the video goes to where the playhead is, so that a new `src` does not jump back to the start, and plays on if it was playing, except in a scene, which has no recording. When the video is over the playhead goes to its end, unless the clock of the finished video leads (`needsOutClock`).
