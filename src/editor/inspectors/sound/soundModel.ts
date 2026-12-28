import type { SoundItem } from "../../../shared/edit";
import { soundOf } from "../../../shared/sound/catalog";
import type { Trial } from "../../../shared/ipc";

export const USUAL = { gain: 1, strength: 0.6, pitch: 0 } as const;
export const MOST_GAIN = 2;

export const loudText = (v: number): string => (v > 0 ? `${Math.round(v)}%` : "Off");
export const pitchText = (v: number): string =>
  v === 0 ? "As made" : `${v > 0 ? "+" : ""}${v} half tone${Math.abs(v) === 1 ? "" : "s"}`;

const NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
export const STYLE_KEY = "style";
export const KEYS = [
  { value: STYLE_KEY, label: "As the style likes" },
  ...["major", "minor"].flatMap((mode) =>
    NAMES.map((n) => ({ value: `${n} ${mode}`, label: `${n} ${mode}` })),
  ),
];

// The sound of a block by itself, as it is in the film.
export const trialOf = (s: SoundItem): Trial => ({
  kind: s.kind,
  secs: (s.end_ms - s.start_ms) / 1000,
  pitch: s.pitch,
  strength: s.strength,
  take: s.take,
});

export const longest = (s: SoundItem): number => Math.round((soundOf(s.kind)?.most ?? 0) * 1000);
