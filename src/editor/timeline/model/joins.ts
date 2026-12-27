import type { EditDoc, Look } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";

export interface Join {
  from: number;
  at: number;
}

export const JOIN_NEAR_MS = 1500;
const SAME_MS = 50;

export function joinsOf(doc: EditDoc, dur: number): Join[] {
  const clips = doc.clips.slice(1).map((c, i) => ({ from: doc.clips[i].src_out_ms, at: c.src_in_ms }));
  const cuts = doc.cuts.filter((c) => c.start_ms > 0).map((c) => ({ from: c.start_ms, at: c.end_ms }));
  return [...clips, ...cuts].filter((j) => j.at < dur);
}

const away = (j: Join, t: number): number => Math.min(Math.abs(t - j.from), Math.abs(t - j.at));

export function joinNear(joins: readonly Join[], t: number, near = JOIN_NEAR_MS): Join | null {
  const best = [...joins].sort((a, b) => away(a, t) - away(b, t))[0];
  return best && away(best, t) <= near ? best : null;
}

export const cutAt = (looks: readonly Look[], at: number): Look | undefined =>
  looks.find((k) => !k.whole && entryOf(k.look)?.place === "cut" && Math.abs(k.start_ms - at) <= SAME_MS);
