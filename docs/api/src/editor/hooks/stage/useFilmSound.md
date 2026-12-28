# src/editor/hooks/stage/useFilmSound.ts

Starts, stops and seeks the file with the added sounds.

## useFilmSound

```ts
export function useFilmSound(ref: RefObject<HTMLAudioElement | null>, { src, playing, outMs, muted, volume, }: { src: string; playing: boolean; outMs: number; muted: boolean; volume: number })
```

It plays at its own pace whatever the speed of the recording is, since the file already lies on the clock of the film. The volume is that of the preview.
