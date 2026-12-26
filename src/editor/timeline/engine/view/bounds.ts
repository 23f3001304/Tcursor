import { isPoint, type Block } from "../../model/blocks";
import { placeOf, RULER, type TrackLayout } from "../../model/tracks";
import type { LiveBlocks } from "./live";
import type { Viewport } from "./viewport";

const EDGE = 6;
const POINT = 9;

export interface Box {
  l: number;
  r: number;
  t: number;
  b: number;
}

export const meets = (p: Box, q: Box): boolean => p.l < q.r && p.r > q.l && p.t < q.b && p.b > q.t;

export function boxesOf(
  want: (b: Block) => boolean,
  live: LiveBlocks,
  tracks: TrackLayout,
  view: Viewport,
): Box[] {
  const out: Box[] = [];
  for (const { b, s, e, gone } of live.all.values()) {
    const at = !gone && want(b) ? placeOf(tracks, b.track, b.row) : null;
    if (!at) continue;
    const y = at.y + RULER - view.y;
    const wide = isPoint(b) ? POINT : 0;
    const [l, r] = [Math.max(0, view.x(s) - wide), Math.min(view.w, view.x(e) + wide)];
    if (r < l - 1 || y + at.h < RULER + EDGE || y > view.h - EDGE) continue;
    out.push({ l, r, t: Math.max(RULER, y), b: y + at.h });
  }
  return out;
}

export function boundsOf(
  ids: ReadonlySet<string>,
  live: LiveBlocks,
  tracks: TrackLayout,
  view: Viewport,
): Box | null {
  const all = boxesOf((b) => ids.has(b.id), live, tracks, view);
  if (!all.length) return null;
  return all.reduce((p, q) => ({
    l: Math.min(p.l, q.l),
    r: Math.max(p.r, q.r),
    t: Math.min(p.t, q.t),
    b: Math.max(p.b, q.b),
  }));
}
