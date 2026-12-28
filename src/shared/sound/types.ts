export const MUSIC = "music";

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

// One sound of the film: an effect from the list, or music. Fields with their usual value are not written.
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
}
