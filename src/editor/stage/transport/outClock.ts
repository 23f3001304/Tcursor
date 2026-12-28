import { clipOf, outDurMs, outOf, type Segment, type TimeMap } from "../../../shared/math/remap";
import { inScene, sceneSegment } from "../../../shared/math/scenes";
import { FRAME_MS, NATURAL_TICK_MAX_DELTA_MS } from "./playback";

export interface ClipTick {
  tOut: number;
  t: number;
  seekTo: number | null;
  ended: boolean;
}

const outLen = (s: Segment) => (s.clipEnd - s.clipStart) / s.factor;

function segAtOut(map: TimeMap, outMs: number): number {
  const i = map.segments.findIndex((s) => outMs < s.outStart + outLen(s));
  return i < 0 ? map.segments.length - 1 : i;
}

export function needsOutClock(map: TimeMap): boolean {
  const first = map.segments[0];
  if (map.scenesFrom !== undefined) return true;
  return first !== undefined && map.segments.some((s) => s.clip !== first.clip);
}

// The last moment that the video shows, on the clock of the recording.
export const lastMs = (map: TimeMap): number => map.segments[map.segments.length - 1]?.clipEnd ?? 0;

// Where playing begins with the playhead here: at the start again when the video is over.
export function playFrom(map: TimeMap, clipMs: number): number {
  const o = outOf(map, clipMs);
  return clipOf(map, o >= outDurMs(map) - FRAME_MS ? 0 : o);
}

// The recording rests during a scene, so time itself moves the film on.
export function sceneTick(map: TimeMap, outMs: number, dtMs: number): ClipTick | null {
  const i = segAtOut(map, outMs);
  const from = map.segments[i];
  if (!from || !sceneSegment(map, from)) return null;
  const o = Math.max(outMs, from.outStart) + Math.max(0, dtMs);
  const here = o < from.outStart + outLen(from) ? from : map.segments[i + 1];
  if (!here)
    return { tOut: outDurMs(map), t: Math.max(from.clipStart, from.clipEnd - 1), seekTo: null, ended: true };
  if (!sceneSegment(map, here))
    return { tOut: here.outStart, t: here.clipStart, seekTo: here.clipStart, ended: false };
  const t = here.clipStart + (o - here.outStart) * here.factor;
  return { tOut: o, t: Math.min(t, here.clipEnd), seekTo: null, ended: false };
}

// Where the video stands. One that has played to its end stops a little before the end of its part.
export function mediaMs(map: TimeMap, v: { currentTime: number; ended: boolean }): number {
  const t = v.currentTime * 1000;
  return v.ended ? Math.max(t + FRAME_MS, map.scenesFrom ?? 0) : t;
}

export function clipTick(map: TimeMap, outMs: number, mediaMs: number, frameMs = FRAME_MS): ClipTick {
  const segs = map.segments;
  const end = outDurMs(map);
  if (segs.length === 0) return { tOut: 0, t: map.trimIn, seekTo: null, ended: true };
  const o = Math.min(Math.max(0, outMs), end);
  let i = segAtOut(map, o);
  const from = segs[i];

  if (!(mediaMs >= from.clipStart - frameMs && mediaMs < from.clipEnd)) {
    const ranOff = mediaMs >= from.clipEnd && mediaMs - from.clipEnd <= NATURAL_TICK_MAX_DELTA_MS;
    if (!ranOff) {
      const stray = clipOf(map, o);
      return { tOut: o, t: stray, seekTo: stray, ended: false };
    }
    while (i + 1 < segs.length && segs[i + 1].clipStart === segs[i].clipEnd && mediaMs >= segs[i + 1].clipEnd)
      i++;
    const next = segs[i + 1];
    if (!next) {
      const last = segs[i];
      return { tOut: end, t: Math.max(last.clipStart, last.clipEnd - 1), seekTo: null, ended: true };
    }
    if (next.clipStart !== segs[i].clipEnd)
      return {
        tOut: next.outStart,
        t: next.clipStart,
        seekTo: inScene(map, next.clipStart) ? null : next.clipStart,
        ended: false,
      };
    i++;
  }

  const s = segs[i];
  const t = Math.max(mediaMs, s.clipStart);
  return { tOut: s.outStart + (t - s.clipStart) / s.factor, t, seekTo: null, ended: false };
}
