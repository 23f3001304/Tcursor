import type { WholeWords, WordsChange } from "../../../../shared/words/types";
import { movedPose, type SnapTol } from "../../arrange/arrangeMath";

export type Pt = readonly [x: number, y: number];

// What a text stands on, in pixels of the canvas: all of it, or the window as the zoom shows it now.
export interface Ground {
  at: Pt;
  size: Pt;
}

// The text's room at rest around its middle, in parts of the ground, without its own turn.
export interface Room {
  half: Pt;
  // How large the words were when it was measured, so it can grow with them before it is measured again.
  size: number;
}

const LEAST = 0.01;
const MOST = 1;
const WIDEST = 3;
const SPARE = 1.02;
// On a window the engine sets letters larger for its height than on the whole picture.
const ON_WINDOW = 1080 / 864;
const STOP = 45;
const NEAR_STOP = 3;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const tidy = (v: number, places = 4): number => +v.toFixed(places);

export const sizeOf = (w: WholeWords): number => (w.face.fill ? w.spot.wide : w.face.size);

export const middleOf = (g: Ground, at: Pt): Pt => [g.at[0] + at[0] * g.size[0], g.at[1] + at[1] * g.size[1]];

export const halfPx = (g: Ground, r: Room, size: number): Pt => {
  const k = size / Math.max(1e-6, r.size);
  return [r.half[0] * k * g.size[0], r.half[1] * k * g.size[1]];
};

// The straight box around it once it is turned.
export function roundTurn([w, h]: Pt, turn: number): Pt {
  const a = (turn * Math.PI) / 180;
  const [s, c] = [Math.abs(Math.sin(a)), Math.abs(Math.cos(a))];
  return [w * c + h * s, w * s + h * c];
}

export function movedAt(from: Pt, by: Pt, half: Pt, g: Ground, snap: SnapTol | null) {
  const { pose, guideX, guideY } = movedPose(
    { cx: from[0], cy: from[1], size: (half[1] * 2) / g.size[1] },
    [by[0] / g.size[0], by[1] / g.size[1]],
    half[0] / Math.max(1e-6, half[1]),
    g.size[0],
    g.size[1],
    snap,
  );
  return { at: [tidy(pose.cx), tidy(pose.cy)] as [number, number], guideX, guideY };
}

export const grown = (middle: Pt, from: Pt, to: Pt): number => {
  const far = (p: Pt) => Math.hypot(p[0] - middle[0], p[1] - middle[1]);
  return far(to) / Math.max(1, far(from));
};

// More lines than were typed: the text goes on below because it is as wide as it may be.
function wraps(w: WholeWords, r: Room, g: Ground): boolean {
  if (w.spot.path !== "straight") return false;
  const em = w.face.size * Math.min(...g.size) * (w.spot.hold === "window" ? ON_WINDOW : 1);
  const lines = (r.half[1] * 2 * g.size[1]) / Math.max(1e-6, em * w.face.leap);
  return Math.round(lines) > w.text.split("\n").length;
}

// The words become `k` times as large. They keep their lines, so what they may take of the width grows
// along when they need it.
export function sizedBy(w: WholeWords, k: number, r: Room, g: Ground): WordsChange {
  const wide = tidy(clamp(w.spot.wide * k, 0.05, WIDEST));
  if (w.face.fill) return { spot: { wide } };
  const size = tidy(clamp(w.face.size * k, LEAST, MOST));
  if (w.spot.path !== "straight" || wraps(w, r, g)) return { face: { size }, spot: { wide } };
  const needs = r.half[0] * 2 * k * SPARE;
  return needs > w.spot.wide
    ? { face: { size }, spot: { wide: tidy(Math.min(WIDEST, needs)) } }
    : { face: { size } };
}

const angleTo = (middle: Pt, p: Pt): number =>
  (Math.atan2(p[1] - middle[1], p[0] - middle[0]) * 180) / Math.PI;

export function turnedTo(was: number, middle: Pt, from: Pt, to: Pt, free: boolean): number {
  const raw = was + angleTo(middle, to) - angleTo(middle, from);
  const turn = raw - 360 * Math.round(raw / 360);
  const stop = Math.round(turn / STOP) * STOP;
  return Math.round(!free && Math.abs(turn - stop) <= NEAR_STOP ? stop : turn);
}

export function inFrame(p: Pt, middle: Pt, half: Pt, turn: number, slack: number): boolean {
  const a = (-turn * Math.PI) / 180;
  const [dx, dy] = [p[0] - middle[0], p[1] - middle[1]];
  const x = dx * Math.cos(a) - dy * Math.sin(a);
  const y = dx * Math.sin(a) + dy * Math.cos(a);
  return Math.abs(x) <= half[0] + slack && Math.abs(y) <= half[1] + slack;
}
