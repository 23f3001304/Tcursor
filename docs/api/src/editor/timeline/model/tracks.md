# src/editor/timeline/model/tracks.ts

Which tracks show and how tall they are.

## RULER

```ts
export const RULER = 28
```

## LEAD

```ts
export const LEAD = 8
```

Space before time 0.

## GAP

```ts
export const GAP = 4
```

Between tracks.

## ROW_GAP

```ts
export const ROW_GAP = 2
```

Between rows of one track.

## TRACK_H

```ts
export const TRACK_H: Record<TrackId, number> = {
  film: 64,
  mic: 48,
  system: 36,
  sound: 28,
  voice: 36,
  music: 36,
  zoom: 44,
  caption: 28,
  layout: 28,
  camera: 28,
  effect: 28,
};
```

Full row heights.

## TRACK_NAMES

```ts
export const TRACK_NAMES: Record<TrackId, string> = {
  film: "Recording",
  mic: "Microphone",
  system: "Computer sound",
  sound: "Sounds",
  voice: "Voice",
  music: "Music",
  zoom: "Zoom",
  caption: "Captions",
  layout: "Layout",
  camera: "Camera",
  effect: "Effects",
};
```

## TrackBox

```ts
export interface TrackBox { id: TrackId; y: number; h: number; rows: number; rowH: number }
```

## TrackLayout

```ts
export interface TrackLayout { all: TrackBox[]; tall: number }
```

## Has

```ts
export interface Has { mic: boolean; system: boolean; webcam: boolean }
```

## Fit

```ts
export interface Fit { room: number; open: TrackId | null }
```

`open` is the working track.

## rowsUsed

```ts
export function rowsUsed(blocks: readonly Block[], id: TrackId): number
```

At least 1.

## withSounds

```ts
export const withSounds = (blocks: readonly Block[], hints: readonly Block[]): Block[]
```

The blocks together with the sounds that a plan offers, so that these have a track to be shown on.

## tracksFor

```ts
export function tracksFor(blocks: readonly Block[], has: Has, also: TrackId | null = null): TrackId[]
```

Sound tracks only with sound. Layout only with a webcam or a layout other than screen only. Camera, sounds and music only when something lies on them. `also` forces a track in, for a card being carried.

## fitTracks

```ts
export function fitTracks(ids: readonly TrackId[], blocks: readonly Block[], fit: Fit): TrackLayout
```

Sizes rows to the room. The working track is kept big while others shrink. Rows never fold or overlap: below the smallest height the timeline scrolls. Spare room becomes empty effect rows, to drop onto.

## WHOLE_LINE

```ts
export const WHOLE_LINE: { ruler: number; slider: number }
```

## naturalTall

```ts
export function naturalTall(blocks: readonly Block[], has: Has): number
```

The timeline height that shows every row at full size, plus one effect row.

## placeOf

```ts
export function placeOf(tracks: TrackLayout, id: TrackId, row: number): { y: number; h: number } | null
```

## rowAt

```ts
export function rowAt(tracks: TrackLayout, id: TrackId, y: number): number
```

The row at `y`, clamped to the rows shown.

### Behaviours

`tracks.test.ts`.
