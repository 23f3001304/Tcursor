import type { Clip, EditDoc } from "../edit";
import { buildTimeMap, type Segment, type TimeMap } from "./remap";

export const SHORTEST_SCENE_MS = 200;
export const LONGEST_SCENE_MS = 600_000;

// A stretch of film without a recording. Its time lies after the end of the recording.
export const isScene = (doc: Pick<EditDoc, "clip_ms">, c: Clip): boolean =>
  doc.clip_ms > 0 && c.src_in_ms >= doc.clip_ms;

// How long the recording and its scenes are together.
export const withScenes = (doc: Pick<EditDoc, "clip_ms" | "clips">, recordedMs: number): number =>
  Math.max(recordedMs, ...doc.clips.filter((c) => isScene(doc, c)).map((c) => c.src_out_ms));

export function timeMapOf(doc: EditDoc, recordedMs: number): TimeMap {
  const map = buildTimeMap(doc.trim, doc.cuts, doc.speed, doc.clips, withScenes(doc, recordedMs));
  return doc.clips.some((c) => isScene(doc, c)) ? { ...map, scenesFrom: doc.clip_ms } : map;
}

export const inScene = (map: TimeMap, clipMs: number): boolean =>
  map.scenesFrom !== undefined && clipMs >= map.scenesFrom;

export const sceneSegment = (map: TimeMap, s: Segment): boolean => inScene(map, s.clipStart);

export function sceneAtOut(map: TimeMap, outMs: number): boolean {
  if (map.scenesFrom === undefined) return false;
  const last = map.segments[map.segments.length - 1];
  const own = map.segments.find((s) => outMs < s.outStart + (s.clipEnd - s.clipStart) / s.factor) ?? last;
  return own !== undefined && sceneSegment(map, own);
}
