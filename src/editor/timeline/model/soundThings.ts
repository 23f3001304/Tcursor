import {
  SOUND_GROUPS,
  SOUNDS,
  soundsIn,
  STYLES,
  type MusicStyle,
  type SoundEntry,
  type SoundGroup,
} from "../../../shared/sound/catalog";
import { MUSIC } from "../../../shared/sound/types";
import type { Thing } from "./things";

// As long as the free stretch it lands on. This is only what it looks like while it is carried.
const CARRIED_MS = 30_000;

export const soundThing = (e: SoundEntry): Thing => ({
  id: "sound",
  name: e.name,
  hint: SOUND_GROUPS.find((g) => g.key === e.group)!.name,
  words: `${e.say} sound noise`,
  mark: "sound",
  kind: "sound",
  len: Math.round(e.secs * 1000),
  sound: { kind: e.key, wave: e.wave, hit: Math.round(e.secs * e.hit * 1000) },
});

export const musicThing = (s: MusicStyle): Thing => ({
  id: "music",
  name: s.name,
  hint: "Music",
  words: `${s.say} music song beat`,
  mark: "music",
  kind: "music",
  len: CARRIED_MS,
  sound: { kind: MUSIC, style: s.key, wave: s.wave, hit: 0 },
});

export const MUSIC_THINGS: readonly Thing[] = STYLES.map(musicThing);
export const SOUND_THINGS: readonly Thing[] = SOUNDS.map(soundThing);
export const thingsIn = (group: SoundGroup): Thing[] => soundsIn(group).map(soundThing);
