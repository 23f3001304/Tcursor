# src/editor/timeline/menus/trackState.ts

Muting sound tracks and hiding captions.

## canHide

```ts
export const canHide = (id: TrackId): boolean
```

Microphone, computer sound, captions and the tracks of added sounds.

## allMuted

```ts
export function allMuted(blocks: readonly Block[], id: TrackId): boolean
```

Whether everything on the track is muted. An empty track is not.

## setShown

```ts
export function setShown(p: ShellProps, id: TrackId, shown: boolean): void
```

Captions have an enabled flag. A sound track is muted by volume 0 and unmuted to volume 1, not to the volume it had before. A track of added sounds is muted by muting all that lies on it, in one step.

## setVolume

```ts
export function setVolume(p: ShellProps, id: "mic" | "system", volume: number): void
```
