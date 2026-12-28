# src/editor/timeline/paint/wave.ts

Draws a sound track's waveform.

## WaveLook

```ts
export interface WaveLook { sound: AudioPeaks | null; gain: number; playhead: number; playing: boolean }
```

## loudest

```ts
export function loudest(peaks: readonly number[], from: number, to: number): number
```

The loudest peak in a span, or a blend of two peaks in a span shorter than one.

## drawWave

```ts
export function drawWave(p: Paint, id: "mic" | "system", look: WaveLook): void
```

One bar every 3px: the loudest peak in that span, or a blend of two peaks when zoomed in past them. Played bars are lit. Bars near the playhead swell while playing. A muted track is faded and drawn at normal height.

Nothing after the end of the recording: a scene has no sound.
