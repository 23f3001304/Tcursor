# src/shared/ipc/sounds.ts

The commands for added sounds (`src-tauri/src/sound/film/commands.rs`).

## FilmSounds

```ts
export interface FilmSounds {
  path: string;
  waves: Record<string, number[]>;
}
```

The added sounds of the film in one file, on the clock of the finished film, and the wave of each. The path is empty when nothing is added.

## filmSounds

```ts
export const filmSounds = (folder: string) => invoke<FilmSounds>("film_sounds", { folder });
```

Makes what is not made yet and mixes it.

## Trial

```ts
export interface Trial {
  kind: string;
  style?: string;
  secs?: number;
  pitch?: number;
  strength?: number;
  take?: number;
}
```

A sound to listen to before it is added. What is missing is as usual, and music plays for 15 seconds.

## trySound

```ts
export const trySound = (trial: Trial) => invoke<ArrayBuffer>("try_sound", { trial });
```

The bytes of a WAV file.
