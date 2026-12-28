import json from "../../../src-tauri/src/sound/catalog.json";
import { MUSIC, SPEECH, type SoundItem } from "./types";

export type SoundGroup = "move" | "hit" | "touch" | "sign" | "paper" | "broken" | "room";

interface Named {
  key: string;
  name: string;
}

// `wave` is how high it stands in each of 32 stretches, from 0 to 9.
export interface SoundEntry extends Named {
  group: SoundGroup;
  say: string;
  secs: number;
  least: number;
  most: number;
  hit: number;
  fills?: boolean;
  wave: string;
}

export interface MusicStyle extends Named {
  say: string;
  bpm: number;
  wave: string;
}

interface Catalog {
  groups: { key: SoundGroup; name: string }[];
  effects: SoundEntry[];
  styles: MusicStyle[];
}

const all = json as unknown as Catalog;

export const SOUND_GROUPS: readonly Catalog["groups"][number][] = all.groups;
export const SOUNDS: readonly SoundEntry[] = all.effects;
export const STYLES: readonly MusicStyle[] = all.styles;

export const soundOf = (key: string): SoundEntry | undefined => SOUNDS.find((e) => e.key === key);
export const styleOf = (key: string | undefined): MusicStyle | undefined => STYLES.find((s) => s.key === key);
export const soundsIn = (group: SoundGroup): SoundEntry[] => SOUNDS.filter((e) => e.group === group);

export const isMusic = (s: SoundItem): boolean => s.kind === MUSIC;
export const isSpeech = (s: SoundItem): boolean => s.kind === SPEECH;
export type SoundKind = "sound" | "music" | "voice";
export const soundKind = (s: SoundItem): SoundKind =>
  isMusic(s) ? "music" : isSpeech(s) ? "voice" : "sound";
export const soundName = (s: SoundItem): string =>
  (isSpeech(s) ? "Voice" : isMusic(s) ? styleOf(s.music?.style)?.name : soundOf(s.kind)?.name) ??
  (isMusic(s) ? "Music" : "Sound");
