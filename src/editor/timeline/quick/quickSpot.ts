import { meets, type Box } from "../engine/view/bounds";

export type Side = "up" | "down" | "right" | "left";

const SIDES: readonly Side[] = ["up", "down", "right", "left"];
const NEAR = 6;
const OVER_TOP = 14;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

export function quickSpot(
  pick: Box,
  size: { w: number; h: number },
  others: readonly Box[],
  view: { w: number; h: number },
  was: Side | null,
): { x: number; y: number; side: Side } {
  const { w, h } = size;
  const x = clamp((pick.l + pick.r - w) / 2, 4, Math.max(4, view.w - w - 16));
  const y = clamp((pick.t + pick.b - h) / 2, -OVER_TOP, view.h - h - 4);
  const spots: Record<Side, [number, number]> = {
    up: [x, pick.t - h - NEAR],
    down: [x, pick.b + NEAR],
    right: [pick.r + NEAR, y],
    left: [pick.l - w - NEAR, y],
  };
  const cost = (side: Side) => {
    const [l, t] = spots[side];
    if (l < 0 || l + w > view.w || t < -OVER_TOP || t + h > view.h) return Infinity;
    const box = { l, r: l + w, t, b: t + h };
    return others.filter((o) => meets(o, box)).length;
  };
  const least = Math.min(...SIDES.map(cost));
  const best = SIDES.find((q) => cost(q) === least) ?? "up";
  const side = least < Infinity && was && cost(was) === least ? was : best;
  return { x: spots[side][0], y: spots[side][1], side };
}
