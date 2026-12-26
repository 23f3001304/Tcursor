# src/editor/timeline/menus/trackState.ts

Muting sound tracks and hiding captions.

## canHide

```ts
export const canHide = (id: TrackId): boolean
```

Microphone, computer sound and captions.

## setShown

```ts
export function setShown(p: ShellProps, id: TrackId, shown: boolean): void
```

Captions have an enabled flag. A sound track is muted by volume 0 and unmuted to volume 1, not to the volume it had before.

## setVolume

```ts
export function setVolume(p: ShellProps, id: "mic" | "system", volume: number): void
```
