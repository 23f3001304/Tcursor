import { factorAt, nextShown, type TimeMap } from "../../../shared/math/remap";

export const FRAME_MS = 1000 / 60;

export interface PlaybackAction {
  seekTo: number | null;
  rate: number;
}

export function playbackAction(map: TimeMap, tMs: number): PlaybackAction {
  const rate = factorAt(map, tMs);
  if (map.segments.some((s) => s.clipStart <= tMs && tMs < s.clipEnd)) return { seekTo: null, rate };
  return { seekTo: nextShown(map, tMs)?.clipStart ?? null, rate };
}

export function isCutJump(map: TimeMap, prevMs: number, tMs: number, frameMs = FRAME_MS): boolean {
  const segs = map.segments;
  for (let i = 1; i < segs.length; i++) {
    const a = segs[i - 1].clipEnd,
      b = segs[i].clipStart;
    if (prevMs >= a - 2 * frameMs && prevMs <= a + 2 * frameMs && Math.abs(tMs - b) <= 2 * frameMs)
      return true;
  }
  return false;
}

export function skipsSource(map: TimeMap, prevMs: number, tMs: number): boolean {
  const segs = map.segments;
  const at = (ms: number) => segs.findIndex((s) => s.clipStart <= ms && ms < s.clipEnd);
  const [from, to] = [at(prevMs), at(tMs)];
  return from >= 0 && segs.some((s, i) => i > from && i <= to && s.clipStart !== segs[i - 1].clipEnd);
}

export const NATURAL_TICK_MAX_DELTA_MS = 500;

export function isNaturalPlaybackTick(
  prevMs: number,
  nextMs: number,
  playing: boolean,
  maxDeltaMs: number = NATURAL_TICK_MAX_DELTA_MS,
): boolean {
  if (!playing) return false;
  const delta = nextMs - prevMs;
  return delta >= 0 && delta <= maxDeltaMs;
}
