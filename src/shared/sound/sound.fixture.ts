import { MUSIC, type SoundItem } from "./types";

export const sound = (
  id: string,
  kind: string,
  start_ms: number,
  end_ms: number,
  over: Partial<SoundItem> = {},
): SoundItem => ({ id, kind, start_ms, end_ms, layer: 0, ...over });

export const music = (id: string, start_ms: number, end_ms: number, over: Partial<SoundItem> = {}) =>
  sound(id, MUSIC, start_ms, end_ms, { music: { style: "warm" }, ...over });
