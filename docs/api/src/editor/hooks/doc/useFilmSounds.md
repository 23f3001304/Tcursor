# src/editor/hooks/doc/useFilmSounds.ts

Keeps the file with the added sounds up to date.

## FilmAudio

```ts
export interface FilmAudio {
  url: string;
  waves: Record<string, number[]>;
}
```

The address of the file, empty without added sounds, and the wave of every sound by its id.

## NO_FILM_AUDIO

```ts
export const NO_FILM_AUDIO: FilmAudio = { url: "", waves: {} };
```

A film without added sounds.

## useFilmSounds

```ts
export function useFilmSounds(folder: string, saved: EditDoc | null): FilmAudio
```

Asks for a new mix a quarter of a second after the last change to something that is heard: the sounds, the cuts, the speed, the order of the clips and the voice, under which the music goes down. The old mix is played until the new one is there. It reads the saved document, because the engine mixes what is on the disk.

`useFilmSounds.test.tsx`: one mix for a row of changes, none for a change that is not heard, and nothing without sounds.
