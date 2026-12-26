import { clipOutMs, type TimeMap } from "../../../shared/math/remap";

export const SPEEDS = ["0.5", "1.5", "2", "4"] as const;

const SNAPS = [0.5, 1, 1.5, 2, 4, 8];
const SNAP_WINDOW = 0.08;

export function snapFactor(v: number): number {
  return SNAPS.find((s) => Math.abs(s - v) <= SNAP_WINDOW) ?? +v.toFixed(2);
}

export const timesText = (factor: number): string => `${+factor.toFixed(2)}×`;

export const totalMs = (spans: readonly { start_ms: number; end_ms: number }[]): number =>
  spans.reduce((sum, s) => sum + s.end_ms - s.start_ms, 0);

export const LONGEST_BLEND_MS = 2000;

export function blendCeiling(map: TimeMap, i: number): number {
  if (i <= 0) return 0;
  const shorter = Math.min(clipOutMs(map, i - 1), clipOutMs(map, i));
  return Math.min(LONGEST_BLEND_MS, Math.floor(shorter / 2));
}

export function playsAt(map: TimeMap, i: number): [number, number] {
  let from = 0;
  for (let k = 0; k < i; k++) from += clipOutMs(map, k);
  return [from, from + clipOutMs(map, i)];
}
