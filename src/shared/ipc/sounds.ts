import { invoke } from "@tauri-apps/api/core";

// The added sounds of the film in one file, on the clock of the finished film, and the wave of each. The path is
// empty when nothing is added.
export interface FilmSounds {
  path: string;
  waves: Record<string, number[]>;
}

export const filmSounds = (folder: string) => invoke<FilmSounds>("film_sounds", { folder });

export interface Trial {
  kind: string;
  style?: string;
  secs?: number;
  pitch?: number;
  strength?: number;
  take?: number;
}

// The bytes of a WAV file.
export const trySound = (trial: Trial) => invoke<ArrayBuffer>("try_sound", { trial });
