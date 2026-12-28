import { LONGEST_SCENE_MS } from "../../../../shared/math/scenes";
import { clock } from "../../../util/clock";
import { isPoint, TRIM_IN, TRIM_OUT, type Block } from "../../model/blocks";
import {
  fitIn,
  MIN_LEN,
  neighbours,
  room,
  rowFor,
  snapSpan,
  snapTo,
  stacks,
  togetherLimits,
} from "../../model/place";

export interface DragSpace {
  blocks: readonly Block[];
  marks: readonly number[];
  near: number;
  dur: number;
}
export interface Dragged {
  moved: Block[];
  guide: number | null;
  tip: string;
}

const SHORTEST_VIDEO = 500;
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

export function marksFor(
  blocks: readonly Block[],
  held: ReadonlySet<string>,
  extra: readonly number[],
  dur: number,
): number[] {
  return [0, dur, ...extra, ...blocks.filter((b) => !held.has(b.id)).flatMap((b) => [b.s, b.e])];
}

function snapPoint(t: number, q: DragSpace): { by: number; at: number } | null {
  const at = snapTo(t, q.marks, q.near);
  return at === null ? null : { by: at - t, at };
}

export function dragTo(
  q: DragSpace,
  from: readonly Block[],
  lead: Block,
  want: number,
  row: number,
): Dragged {
  const snap = isPoint(lead)
    ? snapPoint(lead.s + want, q)
    : snapSpan(lead.s + want, lead.e + want, q.marks, q.near);
  let by = want + (snap?.by ?? 0);
  let to = lead.row;
  if (from.length === 1 && stacks(lead)) {
    by = clamp(by, -lead.s, q.dur - lead.e);
    to = rowFor(lead, q.blocks, { s: lead.s + by, e: lead.e + by }, row);
  } else if (from.length === 1 && !isPoint(lead)) {
    const ids = new Set([lead.id]);
    const rest = q.blocks.filter((b) => !ids.has(b.id));
    const at = fitIn(lead.s + by, lead.e - lead.s, neighbours(lead, rest, row), q.dur);
    if (at !== null) {
      by = at - lead.s;
      to = row;
    } else by = 0;
  } else {
    const [lo, hi] = isPoint(lead)
      ? [-Math.min(...from.map((b) => b.s)), q.dur - Math.max(...from.map((b) => b.e))]
      : togetherLimits(from, q.blocks, q.dur);
    by = clamp(by, lo, hi);
  }
  const moved = from.map((b) => ({ ...b, s: b.s + by, e: b.e + by, row: b.id === lead.id ? to : b.row }));
  const now = moved.find((b) => b.id === lead.id)!;
  const kept = snap && Math.abs(by - want - snap.by) < 0.5;
  return {
    moved,
    guide: kept ? snap.at : null,
    tip: isPoint(lead) ? clock(now.s, 1) : `${clock(now.s, 1)} to ${clock(now.e, 1)}`,
  };
}

export function dragEdge(q: DragSpace, lead: Block, side: "l" | "r", want: number): Dragged {
  const edge = (side === "l" ? lead.s : lead.e) + want;
  const snap = snapTo(edge, q.marks, q.near);
  const v = snap ?? edge;
  let at: number;
  if (lead.kind === "trim") {
    const other = q.blocks.find((b) => b.id === (lead.id === TRIM_IN ? TRIM_OUT : TRIM_IN));
    at =
      side === "r"
        ? clamp(v, 0, Math.max(0, (other?.s ?? q.dur) - SHORTEST_VIDEO))
        : clamp(v, Math.min(q.dur, (other?.e ?? 0) + SHORTEST_VIDEO), q.dur);
  } else {
    const free = room(lead, neighbours(lead, q.blocks), q.dur);
    at =
      side === "l"
        ? clamp(v, Math.min(free.s, lead.s), Math.max(lead.s, lead.e - MIN_LEN))
        : clamp(
            v,
            Math.min(lead.e, lead.s + MIN_LEN),
            lead.scene ? lead.s + LONGEST_SCENE_MS : Math.max(free.e, lead.e),
          );
  }
  const now = side === "l" ? { ...lead, s: at } : { ...lead, e: at };
  const tip =
    lead.kind === "trim"
      ? `${side === "r" ? "Starts" : "Ends"} at ${clock(at, 1)}`
      : `${((now.e - now.s) / 1000).toFixed(1)} s`;
  return { moved: [now], guide: snap !== null && Math.abs(at - snap) < 0.5 ? snap : null, tip };
}

export function clipUnder(blocks: readonly Block[], held: string, t: number): Block | null {
  return blocks.find((b) => b.kind === "clip" && b.id !== held && t >= b.s && t < b.e) ?? null;
}
