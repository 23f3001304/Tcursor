import { MUSIC, SPEECH, type SoundItem, type Speech } from "./types";

export const sound = (
  id: string,
  kind: string,
  start_ms: number,
  end_ms: number,
  over: Partial<SoundItem> = {},
): SoundItem => ({ id, kind, start_ms, end_ms, layer: 0, ...over });

export const music = (id: string, start_ms: number, end_ms: number, over: Partial<SoundItem> = {}) =>
  sound(id, MUSIC, start_ms, end_ms, { music: { style: "warm" }, ...over });

// Something that was said: a word every 500 ms, each 400 ms long.
export const said = (say: string, over: Partial<Speech> = {}): Speech => {
  const words = say.split(" ").map((text, i) => ({ text, start_ms: i * 500, end_ms: i * 500 + 400 }));
  return { say, voice: "Ada", file: "voice_test.wav", ms: words.length * 500, words, ...over };
};
export const voice = (id: string, start_ms: number, speech: Speech, over: Partial<SoundItem> = {}) =>
  sound(id, SPEECH, start_ms, start_ms + speech.ms, { speech, ...over });
