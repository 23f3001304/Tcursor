import type { Block, Span, TrackId } from "../../model/blocks";
import { isPoint, leastWide, TRIM_IN } from "../../model/blocks";
import { fitIn, musicSpot, neighbours, room, rowFor, stacks } from "../../model/place";
import { placeOf, RULER, type TrackBox, type TrackLayout } from "../../model/tracks";
import type { Viewport } from "../view/viewport";

export type Part = "move" | "l" | "r";
export interface Hit {
  block: Block;
  part: Part;
}
export interface Scene {
  view: Viewport;
  tracks: TrackLayout;
  blocks: readonly Block[];
}

const EDGE = 7;
const POINT = 9;
export const NEW_ZOOM = { want: 3000, least: 800, px: 24 };

export function trackAt({ view, tracks }: Scene, y: number): TrackBox | null {
  if (y < RULER) return null;
  const v = y - RULER + view.y;
  return tracks.all.find((t) => v >= t.y && v < t.y + t.h) ?? null;
}

function trimHandle(b: Block, x: number, view: Viewport): Hit | null {
  const start = b.id === TRIM_IN;
  const edge = view.x(start ? b.e : b.s);
  const off = start ? x - edge : edge - x;
  return off > -5 && off < EDGE + 2 ? { block: b, part: start ? "r" : "l" } : null;
}

export function hitAt(scene: Scene, x: number, y: number): Hit | null {
  const track = trackAt(scene, y);
  if (!track) return null;
  const { view } = scene;
  const mine = scene.blocks.filter((b) => b.track === track.id);
  for (const b of mine) {
    const got = b.kind === "trim" && trimHandle(b, x, view);
    if (got) return got;
  }
  const v = y - RULER + view.y;
  for (let i = mine.length - 1; i >= 0; i--) {
    const b = mine[i];
    if (b.kind === "trim") continue;
    const at = placeOf(scene.tracks, b.track, b.row)!;
    if (v < at.y || v >= at.y + at.h) continue;
    const a = view.x(b.s);
    const z = Math.max(view.x(b.e), a + leastWide(b));
    if (isPoint(b)) {
      if (Math.abs(x - a) <= POINT) return { block: b, part: "move" };
      continue;
    }
    if (x < a - 1 || x > z + 1) continue;
    const grip = Math.min(EDGE, (z - a) / 4);
    const edges = z - a > 14;
    return { block: b, part: edges && x < a + grip ? "l" : edges && x > z - grip ? "r" : "move" };
  }
  return null;
}

const probe = (track: TrackId, s: number, e: number, row = 0): Block => ({
  id: "",
  kind: "zoom",
  track,
  s,
  e,
  row,
  label: "",
  hint: "",
  rampIn: 0,
  rampOut: 0,
});

export function emptySpot(scene: Scene, x: number, y: number): Span | null {
  const track = trackAt(scene, y);
  const { view, blocks } = scene;
  if (track?.id !== "zoom" || hitAt(scene, x, y)) return null;
  const t = view.t(x);
  if (t < 0 || t > view.dur) return null;
  const free = room({ s: t, e: t }, neighbours(probe("zoom", t, t), blocks), view.dur);
  const len = Math.min(free.e - free.s, Math.max(NEW_ZOOM.want, NEW_ZOOM.px / view.scale));
  if (len < NEW_ZOOM.least) return null;
  const s = Math.max(free.s, Math.min(free.e - len, t - len / 2));
  return { s, e: s + len };
}

export function dropSpot(
  { view, blocks }: Scene,
  thing: Block,
  row: number,
  at: number,
): (Span & { row: number }) | null {
  const len = Math.min(thing.e - thing.s, view.dur);
  const want = Math.max(0, Math.min(at, view.dur - len));
  if (thing.kind === "music") return musicSpot(blocks, view.dur, Math.max(0, Math.min(at, view.dur)));
  if (stacks(thing)) {
    const span = { s: want, e: want + len };
    return { ...span, row: rowFor(thing, blocks, span, row) };
  }
  const s = fitIn(want, len, neighbours({ ...thing, row }, blocks), view.dur);
  return s === null ? null : { s, e: s + len, row };
}
