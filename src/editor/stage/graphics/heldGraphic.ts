import type { Stand } from "../../../shared/looks/types";
import type { Held, Pose } from "../frame/held";
import { movedAt, roundTurn, type Ground, type Pt } from "../words/drag/frameMath";

export interface GraphicBox {
  id: string;
  layer: number;
  stand: Stand | undefined;
  // What it lies on, and its room there at rest: left, top, right and bottom in parts of the ground.
  ground: Ground;
  area: readonly [number, number, number, number];
  page: Pt;
}

const SMALLEST = 0.1;
const LARGEST = 4;
const FAR = 1.5;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const tidy = (v: number) => +v.toFixed(4);

function turnBy([x, y]: Pt, turn: number): Pt {
  const a = (turn * Math.PI) / 180;
  const [s, c] = [Math.sin(a), Math.cos(a)];
  return [x * c - y * s, x * s + y * c];
}

// The engine moves, sizes and turns a graphic around the middle of the page, wherever its parts lie. A frame
// that is pulled keeps its own middle, so the place changes along with the size and the turn.
export function heldGraphic({ id, layer, stand, ground, area, page }: GraphicBox): Held {
  const { at = [0, 0], size = 1, turn = 0 } = stand ?? {};
  const [l, t, r, b] = area;
  const off: Pt = [
    ground.at[0] + ((l + r) / 2) * ground.size[0] - page[0] / 2,
    ground.at[1] + ((t + b) / 2) * ground.size[1] - page[1] / 2,
  ];
  const half: Pt = [((r - l) / 2) * ground.size[0], ((b - t) / 2) * ground.size[1]];
  const poseOf = (at: Pt, size: number, turn: number): Pose => {
    const [x, y] = turnBy([off[0] * size, off[1] * size], turn);
    return {
      middle: [page[0] * (0.5 + at[0]) + x, page[1] * (0.5 + at[1]) + y],
      half: [half[0] * size, half[1] * size],
      turn,
    };
  };
  const pose = poseOf(at, size, turn);
  const { middle } = pose;
  const whole: Ground = { at: [0, 0], size: page };
  const atFor = (to: Pt, size: number, turn: number): [number, number] => {
    const { middle: from } = poseOf([0, 0], size, turn);
    const part = (i: 0 | 1) => tidy(clamp((to[i] - from[i]) / page[i], -FAR, FAR));
    return [part(0), part(1)];
  };
  return {
    ...pose,
    id,
    layer,
    size,
    ground: whole,
    title: "Drag to move it, double click to change its words",
    moved: (by, snap) => {
      const from: Pt = [middle[0] / page[0], middle[1] / page[1]];
      const next = movedAt(from, by, roundTurn(pose.half, turn), whole, snap);
      const at = atFor([next.at[0] * page[0], next.at[1] * page[1]], size, turn);
      const { guideX, guideY } = next;
      return { pose: poseOf(at, size, turn), change: { stand: { at } }, guideX, guideY };
    },
    grown: (by) => {
      const next = tidy(clamp(size * by, SMALLEST, LARGEST));
      const at = atFor(middle, next, turn);
      return { pose: poseOf(at, next, turn), change: { stand: { size: next, at } }, size: next };
    },
    turned: (to) => {
      const at = atFor(middle, size, to);
      return { pose: poseOf(at, size, to), change: { stand: { turn: to, at } } };
    },
  };
}
