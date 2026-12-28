import type { CaptionWord } from "../edit";

export const MUSIC = "music";
export const SPEECH = "speech";

export type MusicPart = "intro" | "build" | "main" | "break" | "end";

// What is missing is chosen by the style. Moments are those of the recording.
export interface Music {
  style: string;
  bpm?: number;
  key?: string;
  energy?: number[];
  parts?: { at_ms: number; part: MusicPart }[];
  hits?: number[];
}

// What is to be said. What is missing is as usual for the voice, and without a voice it is the picked one.
export interface Say {
  say: string;
  voice?: string;
  how?: string;
  pace?: number;
  language?: string;
}

// Something that was said for the film, and when each word is heard in its file.
export interface Speech extends Say {
  file: string;
  ms: number;
  part?: [from: number, to: number];
  words: CaptionWord[];
  // The times of the words were worked out from the sound.
  guessed?: boolean;
}

// One sound of the film: an effect from the list, music, or something that was said. Fields with their usual value are not written.
export interface SoundItem {
  id: string;
  start_ms: number;
  end_ms: number;
  kind: string;
  gain?: number;
  fade_in_ms?: number;
  fade_out_ms?: number;
  muted?: boolean;
  pitch?: number;
  strength?: number;
  take?: number;
  whole?: boolean;
  layer: number;
  music?: Music;
  speech?: Speech;
}

export type MusicChange = { [K in keyof Music]?: Music[K] | null };

export interface SoundChange {
  kind?: string;
  start_ms?: number;
  end_ms?: number;
  gain?: number;
  fade_in_ms?: number;
  fade_out_ms?: number;
  muted?: boolean;
  pitch?: number;
  strength?: number;
  take?: number;
  whole?: boolean;
  layer?: number;
  music?: MusicChange;
  speech?: Speech;
}
