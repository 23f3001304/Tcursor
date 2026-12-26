# src/shared/ipc/media.ts

The part of the IPC client that gives the timeline its audio data. `ipc.ts` re-exports it, so `from "../shared/ipc"` works everywhere.

## AudioPeaks

```ts
export interface AudioPeaks { per_sec: number; peaks: number[] }
```

How loud a track is over time - mirrors Rust `export::preview::peaks::AudioPeaks`. `peaks[i]` is the height, 0 to 255, at `i / per_sec` seconds after the first video frame, the same zero as every region in the document. The list may end before the recording does; there is no sound after it.

## audioPeaks

```ts
export const audioPeaks: (folder: string, which: "system" | "mic") => Promise<AudioPeaks>
```

The volume values of one track. `peaks` is empty when the track was not recorded. Usually made in the background after a recording ends; otherwise the first call reads the whole track and later ones are instant.
