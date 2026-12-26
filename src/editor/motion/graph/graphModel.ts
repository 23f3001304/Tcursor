import { ease } from "../../timeline/model/layoutTrack";
import { parseKeys, toKeys, type KeyMode } from "../keys";
import { graphKeys, r2, sampleRamp, SAMPLES_PER_RAMP } from "./graphCoords";

export type Lane = "zoom" | "layout" | "cam" | "text";
export interface RampSpec {
  easing: string;
  durMs: number;
}

export interface GraphInput {
  lane: Lane;
  startMs: number;
  endMs: number;
  rampIn: RampSpec;
  rampOut: RampSpec | null;
  peak: number;
  prev?: { endMs: number; easingOut: string; durMs: number } | null;
  next?: { startMs: number; easingIn: string; durMs: number } | null;
}

export interface GraphKey {
  i: number;
  x: number;
  y: number;
  inX: number;
  inY: number;
  outX: number;
  outY: number;
  mode: KeyMode;
}
export interface GraphRamp {
  which: "in" | "out";
  x0: number;
  x1: number;
  path: string;
  keys: GraphKey[] | null;
  editable: boolean;
}
export interface GraphModel {
  width: number;
  height: number;
  plot: { x: number; y: number; w: number; h: number };
  pxPerMs: number;
  restY: number;
  peakY: number;
  ramps: GraphRamp[];
  hold: { x0: number; x1: number } | null;
  area: string;
  ghosts: string[];
}

export const GRAPH_W = 320;
export const GRAPH_H = 112;

export const GHOST_PX = 14;
const GHOST_SAMPLES = 16;
const PAD_Y = 12;
const HOLD_SHARE = 0.6;

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

export const baseOf = (lane: Lane) => (lane === "zoom" ? 1 : 0);

export function shownMs(input: GraphInput): number {
  const span = Math.max(1, input.endMs - input.startMs);
  const ramps = Math.max(0, input.rampIn.durMs) + Math.max(0, input.rampOut?.durMs ?? 0);
  return ramps > 0 ? Math.min(span, ramps * (1 + HOLD_SHARE)) : span;
}

export function buildGraph(
  input: GraphInput,
  width = GRAPH_W,
  height = GRAPH_H,
  shown = shownMs(input),
): GraphModel {
  const plot = {
    x: GHOST_PX,
    y: PAD_Y,
    w: Math.max(1, width - GHOST_PX * 2),
    h: Math.max(1, height - PAD_Y * 2),
  };
  const base = baseOf(input.lane);
  const peak = input.peak;
  const pxPerMs = plot.w / shown;
  const right = plot.x + plot.w;

  const specs: { which: "in" | "out"; spec: RampSpec }[] = [{ which: "in", spec: input.rampIn }];
  if (input.rampOut) specs.push({ which: "out", spec: input.rampOut });
  const parsed = specs.map((s) => parseKeys(s.spec.easing));
  const values = specs.map((s, i) => sampleRamp(s.spec, parsed[i], base, peak, s.which));

  const all = [base, peak, ...values.flat()];
  const reach = Math.max(...all) - Math.min(...all);
  const pad = reach * 0.08 || 0.08;
  const lo = Math.min(...all) - pad;
  const hi = Math.max(...all) + pad;
  const yPx = (v: number) => plot.y + plot.h * (1 - (v - lo) / Math.max(1e-6, hi - lo));

  const lenIn = Math.max(0, input.rampIn.durMs) * pxPerMs;
  const lenOut = Math.max(0, input.rampOut?.durMs ?? 0) * pxPerMs;
  const lines = specs.map((s, i) => {
    const x0 = s.which === "in" ? plot.x : right - lenOut;
    const x1 = s.which === "in" ? plot.x + lenIn : right;
    const pts = values[i].map((v, n) => `${r2(x0 + (n / SAMPLES_PER_RAMP) * (x1 - x0))} ${r2(yPx(v))}`);
    return { x0, x1, pts: pts.join(" L ") };
  });
  const ramps: GraphRamp[] = specs.map((s, i) => ({
    which: s.which,
    x0: r2(lines[i].x0),
    x1: r2(lines[i].x1),
    path: `M ${lines[i].pts}`,
    keys: parsed[i] ? graphKeys(parsed[i]!, lines[i].x0, lines[i].x1, s.which, base, peak, yPx) : null,
    editable: parsed[i] !== null || toKeys(s.spec.easing) !== null,
  }));

  const restY = r2(yPx(base));
  const peakY = r2(yPx(peak));
  const holdFrom = plot.x + lenIn;
  const holdTo = right - lenOut;

  const ghost = (toX: number, ms: number, easing: string, falling: boolean) => {
    const dur = Math.max(1, ms);
    const pts = Array.from({ length: GHOST_SAMPLES + 1 }, (_, i) => {
      const off = (i / GHOST_SAMPLES) * GHOST_PX;
      const p = clamp01(off / pxPerMs / dur);
      const e = falling ? 1 - ease(easing, 1 - p) : ease(easing, p);
      return `${r2(falling ? toX - off : toX + off)} ${r2(yPx(base + (peak - base) * e))}`;
    });
    return `M ${(falling ? pts.reverse() : pts).join(" L ")}`;
  };
  const ghosts: string[] = [];
  if (input.prev) ghosts.push(ghost(plot.x, input.prev.durMs, input.prev.easingOut, true));
  if (input.next) ghosts.push(ghost(right, input.next.durMs, input.next.easingIn, false));

  return {
    width,
    height,
    plot,
    pxPerMs,
    restY,
    peakY,
    ramps,
    hold: holdTo > holdFrom ? { x0: r2(holdFrom), x1: r2(holdTo) } : null,
    area: `M ${ramps[0].x0} ${restY} L ${lines.map((l) => l.pts).join(" L ")} L ${ramps[ramps.length - 1].x1} ${restY} Z`,
    ghosts,
  };
}
