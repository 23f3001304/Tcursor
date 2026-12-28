import { LAYERED, type Block, type Span } from "./blocks";
import { restack } from "./rows";

export const MIN_LEN = 300;

export interface Spot extends Span {
  row: number;
}

export const neighbours = (b: Block, all: readonly Block[], row = b.row): Block[] =>
  all.filter(
    (o) =>
      o.kind !== "layout" &&
      o.id !== b.id &&
      o.track === b.track &&
      o.row === row &&
      o.kind !== "trim" &&
      clash(b, o),
  );

const clash = (a: Block, b: Block) => (a.kind === "clip") === (b.kind === "clip");

export function room(b: Span, others: readonly Span[], dur: number): Span {
  return {
    s: others.reduce((m, o) => (o.e <= b.s ? Math.max(m, o.e) : m), 0),
    e: others.reduce((m, o) => (o.s >= b.e ? Math.min(m, o.s) : m), dur),
  };
}

const SHORTEST_MUSIC = 1000;
// A film has one music at a time. A new one takes the free stretch around `at`, or the place of the one there.
export function musicSpot(blocks: readonly Block[], dur: number, at: number): Spot {
  const all = blocks.filter((b) => b.kind === "music");
  const far = (b: Block) => Math.max(b.s - at, at - b.e, 0);
  const free = room({ s: at, e: at }, all, dur);
  const near = [...all].sort((a, b) => far(a) - far(b))[0];
  if (near && ((at >= near.s && at < near.e) || free.e - free.s < SHORTEST_MUSIC))
    return { s: near.s, e: near.e, row: near.row };
  return { ...free, row: 0 };
}

export function fitIn(want: number, len: number, others: readonly Span[], dur: number): number | null {
  let from = 0;
  let best: number | null = null;
  for (const o of [...others].sort((a, b) => a.s - b.s).concat({ s: dur, e: dur })) {
    if (o.s - from >= len) {
      const at = Math.min(Math.max(want, from), o.s - len);
      if (best === null || Math.abs(at - want) < Math.abs(best - want)) best = at;
    }
    from = Math.max(from, o.e);
  }
  return best;
}

export function togetherLimits(
  group: readonly Block[],
  all: readonly Block[],
  dur: number,
): [number, number] {
  const ids = new Set(group.map((b) => b.id));
  const rest = all.filter((b) => !ids.has(b.id));
  let lo = -Infinity;
  let hi = Infinity;
  for (const b of group) {
    const free = room(b, neighbours(b, rest), dur);
    lo = Math.max(lo, free.s - b.s);
    hi = Math.min(hi, free.e - b.e);
  }
  return [Math.min(0, lo), Math.max(0, hi)];
}

export function snapTo(t: number, marks: readonly number[], near: number): number | null {
  let best: number | null = null;
  for (const m of marks)
    if (Math.abs(m - t) < near && (best === null || Math.abs(m - t) < Math.abs(best - t))) best = m;
  return best;
}

export function snapSpan(
  s: number,
  e: number,
  marks: readonly number[],
  near: number,
): { by: number; at: number } | null {
  const a = snapTo(s, marks, near);
  const b = snapTo(e, marks, near);
  if (a !== null && (b === null || Math.abs(a - s) <= Math.abs(b - e))) return { by: a - s, at: a };
  return b === null ? null : { by: b - e, at: b };
}

export function freeRow(span: Span, others: readonly Block[], from = 0): number {
  let row = from;
  while (others.some((o) => o.row === row && span.s < o.e && span.e > o.s)) row++;
  return row;
}

export const stacks = (b: Block): boolean => LAYERED.has(b.kind) || b.kind === "layout";

export function rowFor(b: Block, all: readonly Block[], span: Span, from: number): number {
  const others = all.filter((o) => o.track === b.track && o.id !== b.id);
  if (b.kind !== "layout") return freeRow(span, others, from);
  return restack([...others, { ...b, ...span }]).find((o) => o.id === b.id)!.row;
}
