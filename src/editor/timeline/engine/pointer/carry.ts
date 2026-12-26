import { clock } from "../../../util/clock";
import type { Block, Span } from "../../model/blocks";
import { snapTo } from "../../model/place";
import { RULER } from "../../model/tracks";
import type { Engine } from "../Engine";
import { dropSpot } from "./hit";
import { rowUnder, spaceOf, topOf } from "./holds";

export interface Carried {
  probe: Block;
  name: string;
}

export function carryOver(
  line: Engine,
  what: Carried | null,
  e?: { clientX: number; clientY: number },
): boolean {
  const { view, pointer } = line;
  line.drop = line.guide = line.tip = null;
  line.wake();
  const p = what && e ? pointer.at(e) : null;
  if (!what || !p || p.x < 0 || p.x > view.w || p.y < RULER - 8 || p.y > view.h) return false;
  const { probe, name } = what;
  const q = spaceOf(line, new Set());
  const want = view.time(p.x);
  const at = snapTo(want, q.marks, q.near) ?? want;
  const row = rowUnder(line, probe, p.y);
  const spot = dropSpot(line, probe, row, at);
  if (!spot) return false;
  line.drop = { ...probe, ...spot };
  line.guide = at !== want && Math.abs(spot.s - at) < 0.5 ? at : null;
  line.tip = {
    x: view.x(spot.s),
    y: topOf(line, probe.track, spot.row),
    text: `${name} at ${clock(spot.s, 1)}`,
  };
  return true;
}

export function landIt(line: Engine): (Span & { row: number }) | null {
  const got = line.drop;
  carryOver(line, null);
  return got && { s: got.s, e: got.e, row: got.row };
}
