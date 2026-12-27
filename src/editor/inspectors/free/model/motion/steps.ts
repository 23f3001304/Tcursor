import type { Pose, Step, Wave, WholeWords, WordsChange } from "../../../../../shared/words/types";
import { MAX_STEPS, MAX_WAVES, STEP, WAVE } from "../../../../../shared/words/words";
import { BYS, EASES, labelIn, ORDERS } from "../options";
import { isRest, sayPose } from "./pose";

export type Part = "come" | "stay" | "leave";
export interface StepAt {
  step: Step;
  at: number;
}
export type Parts = Record<Part, StepAt[]>;

const TOUCH = 0.05;
const over = (s: Step): number => s.at + s.secs + s.spread;

// The first movement is how it comes in, with those that join it before it is done, or that go on from it
// when it does not end at rest. A text that begins at rest is there from the start, so everything it does
// belongs to the time it stays.
export function partsOf(w: WholeWords): Parts {
  const all = w.steps.map((step, at) => ({ step, at }));
  const leave = all.filter((s) => s.step.end);
  const rest = all.filter((s) => !s.step.end).sort((a, b) => a.step.at - b.step.at || a.at - b.at);
  const come: StepAt[] = [];
  let done = isRest(w.from) ? -1 : Infinity;
  for (const s of rest) {
    if (s.step.at >= done) break;
    come.push(s);
    const settled = come.some((c) => isRest(c.step.to));
    done = Math.max(...come.map((c) => over(c.step))) + (settled ? 0 : TOUCH);
  }
  return { come, stay: rest.slice(come.length), leave };
}

const secs = (v: number): string => `${+v.toFixed(2)} s`;

export function sayStep(w: WholeWords, { step, at }: StepAt, part: Part): string {
  const first = part === "come" && partsOf(w).come[0]?.at === at;
  if (first) return sayPose(w.from, "in");
  return sayPose(step.to, part === "leave" ? "out" : "on");
}

export function sayTiming(s: Step, part: Part): string {
  const said = [secs(s.secs + (s.by === "all" ? 0 : s.spread))];
  if (part === "stay") said.unshift(`At ${secs(s.at)}`);
  else if (s.at > 0) said.unshift(part === "come" ? `After ${secs(s.at)}` : `Done ${secs(s.at)} early`);
  const by = labelIn(BYS, s.by).toLowerCase();
  said.push(s.by === "all" || s.spread === 0 ? "all at once" : `${by} by ${by}`);
  if (s.by !== "all" && s.spread > 0 && s.order !== "first")
    said.push(labelIn(ORDERS, s.order).toLowerCase());
  if (s.ease !== "smooth") said.push(labelIn(EASES, s.ease).toLowerCase());
  return said.join(", ");
}

const SHAPE_SAID: Record<Wave["shape"], string> = {
  sway: "Sways",
  beat: "Beats",
  hop: "Hops",
  shake: "Shakes",
  drift: "Drifts",
  round: "Goes on and on",
};
const WHAT_SAID: Record<Wave["what"], string> = {
  y: "up and down",
  x: "side to side",
  z: "nearer and back",
  turn: "as it turns",
  flip: "as it flips over",
  spin: "as it spins round",
  size: "in size",
  wide: "wide and narrow",
  tall: "tall and flat",
  slant: "leaning",
  alpha: "in and out of sight",
  blur: "in and out of focus",
  bold: "in thickness",
  weight: "in weight",
  width: "in width",
  apart: "apart and together",
  room: "in the room it takes",
};
const ROUND_SAID: Partial<Record<Wave["what"], string>> = {
  turn: "Keeps turning",
  flip: "Keeps flipping over",
  spin: "Keeps spinning round",
};
export const sayWave = (v: Wave): string =>
  (v.shape === "round" && ROUND_SAID[v.what]) || `${SHAPE_SAID[v.shape]} ${WHAT_SAID[v.what]}`;
export const sayWaveTiming = (v: Wave): string => {
  const by = labelIn(BYS, v.by).toLowerCase();
  return `Every ${secs(v.secs)}, ${v.by === "all" ? "all together" : `${by} by ${by}`}`;
};

export const HIDDEN: Partial<Pose> = { y: 0.6, alpha: 0 };
const NEW: Record<Part, Partial<Step>> = {
  come: { secs: 0.7, spread: 0.4 },
  stay: { secs: 0.6, spread: 0.3, by: "word", to: { size: 1.25 } },
  leave: { end: true, secs: 0.5, spread: 0.2, to: { y: -0.6, alpha: 0 } },
};

export const canAdd = (w: WholeWords): boolean => w.steps.length < MAX_STEPS;

export function addStep(w: WholeWords, part: Part, atSecs = 0): WordsChange | null {
  if (!canAdd(w)) return null;
  const at = part === "stay" ? Math.max(0, Math.round(atSecs * 20) / 20) : 0;
  const steps = [...w.steps, { ...STEP, ...NEW[part], at }];
  return part === "come" && isRest(w.from) ? { from: HIDDEN, steps } : { steps };
}
export const patchStep = (w: WholeWords, at: number, patch: Partial<Step>): WordsChange => ({
  steps: w.steps.map((s, i) => (i === at ? { ...s, ...patch } : s)),
});
export function dropStep(w: WholeWords, at: number): WordsChange {
  const steps = w.steps.filter((_, i) => i !== at);
  const last = partsOf(w).come.length === 1 && partsOf(w).come[0].at === at;
  return last ? { from: null, steps } : { steps };
}

export const addWave = (w: WholeWords): WordsChange | null =>
  w.waves.length < MAX_WAVES ? { waves: [...w.waves, WAVE] } : null;
export const patchWave = (w: WholeWords, at: number, patch: Partial<Wave>): WordsChange => ({
  waves: w.waves.map((v, i) => (i === at ? { ...v, ...patch } : v)),
});
export const dropWave = (w: WholeWords, at: number): WordsChange => ({
  waves: w.waves.filter((_, i) => i !== at),
});
