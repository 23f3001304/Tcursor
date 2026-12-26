import { LAYERED, seenAt, type Block, type TrackId } from "../../model/blocks";
import { placeOf, rowAt, RULER } from "../../model/tracks";
import type { Engine } from "../Engine";
import { clipUnder, dragEdge, dragTo, marksFor, type DragSpace } from "./drag";

export interface Base {
  x: number;
  y: number;
  t0: number;
  v0: number;
  moved: boolean;
}
export type Hold = Base &
  (
    | { kind: "seek" }
    | { kind: "pan"; at0: number; y0: number; trail: { x: number; y: number; at: number }[] }
    | { kind: "box"; keep: ReadonlySet<string> }
    | { kind: "move" | "l" | "r"; lead: Block; from: Block[]; alone: boolean }
    | { kind: "order"; lead: Block; over: string | null }
  );

const SNAP_PX = 6;
const CLICKS_FROM = 0.014;
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

export const topOf = ({ tracks, view }: Engine, track: TrackId, row: number): number =>
  (placeOf(tracks, track, row)?.y ?? 0) + RULER - view.y;

export function rowUnder({ tracks, view }: Engine, b: Block, y: number): number {
  return LAYERED.has(b.kind) ? rowAt(tracks, b.track, y - RULER + view.y) : b.row;
}

export function spaceOf({ view, state, time, blocks }: Engine, held: ReadonlySet<string>): DragSpace {
  const near = view.scale > CLICKS_FROM ? state.clicks : [];
  return {
    blocks,
    marks: marksFor(blocks, held, [time(), ...near], view.dur),
    near: state.snap ? SNAP_PX / view.scale : 0,
    dur: view.dur,
  };
}

type HoldOf<K extends Hold["kind"]> = Extract<Hold, { kind: K }>;

function boxed(line: Engine, h: HoldOf<"box">, p: { x: number; y: number }): string[] {
  const { view, tracks, blocks } = line;
  const [t0, t1] = [h.t0, view.t(p.x)].sort((a, b) => a - b);
  const [v0, v1] = [h.v0, p.y - RULER + view.y].sort((a, b) => a - b);
  const got = blocks.filter((b) => {
    const at = b.kind === "trim" ? null : placeOf(tracks, b.track, b.row);
    return at && at.y + at.h > v0 && at.y < v1 && b.e >= t0 && b.s <= t1;
  });
  return [...new Set([...h.keep, ...got.map((b) => b.id)])];
}

function carryBlocks(line: Engine, h: HoldOf<"move" | "l" | "r">, p: { x: number; y: number }): void {
  const { view, moves } = line;
  const { lead, from } = h;
  const q = spaceOf(line, new Set(from.map((b) => b.id)));
  const by = view.t(p.x) - h.t0;
  const got =
    h.kind === "move" ? dragTo(q, from, lead, by, rowUnder(line, lead, p.y)) : dragEdge(q, lead, h.kind, by);
  moves.hint(got.moved);
  const now = got.moved.find((b) => b.id === lead.id)!;
  const x = h.kind === "move" ? view.x((now.s + now.e) / 2) : view.x(h.kind === "l" ? now.s : now.e);
  line.guide = got.guide;
  line.tip = { x, y: topOf(line, now.track, now.row), text: got.tip };
}

export function dragHold(line: Engine, h: Hold, p: { x: number; y: number }): void {
  const { view, on } = line;
  if (Math.hypot(p.x - h.x, p.y - h.y) > 3) h.moved = true;
  if (h.kind === "seek") return on.seek(view.time(p.x));
  if (!h.moved) return;
  if (h.kind === "pan") {
    view.scrollTo(h.at0 - (p.x - h.x) / view.scale);
    view.rollTo(h.y0 - (p.y - h.y));
    h.trail = [...h.trail.slice(-5), { ...p, at: performance.now() }];
  } else if (h.kind === "box") on.pick(boxed(line, h, p));
  else if (h.kind === "order") h.over = clipUnder(line.blocks, h.lead.id, view.t(p.x))?.id ?? null;
  else carryBlocks(line, h, p);
}

export function show(line: Engine, h: Base & { lead: Block }): void {
  const at = line.state.playing ? null : seenAt(h.lead, line.view.time(h.x), line.time());
  if (at !== null) line.on.seek(at);
}

export function edgeRoll({ view }: Engine, h: Hold, p: { x: number; y: number }, dt: number): boolean {
  if (!h.moved || h.kind === "pan") return false;
  const { y, at } = view;
  if (h.kind === "box" || (h.kind === "move" && h.from.length === 1 && h.lead.track === "effect")) {
    const by = p.y > view.h - 22 ? p.y - view.h + 22 : p.y < RULER + 10 ? p.y - RULER - 10 : 0;
    if (by) view.rollTo(y + clamp(by, -40, 40) * 9 * dt);
  }
  const push = p.x > view.w - 32 ? p.x - view.w + 32 : p.x < 32 ? p.x - 32 : 0;
  if (push && !view.whole) view.scrollTo(at + (clamp(push, -64, 64) * 14 * dt) / view.scale);
  return view.y !== y || view.at !== at;
}
