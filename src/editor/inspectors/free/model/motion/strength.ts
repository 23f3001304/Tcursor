import { MOTIONS } from "../../../../../shared/words/recipes";
import type { Pose, WholeWords, Words, WordsChange } from "../../../../../shared/words/types";
import { whole } from "../../../../../shared/words/words";

const FAR = [
  "x",
  "y",
  "z",
  "turn",
  "flip",
  "spin",
  "slant",
  "blur",
  "bold",
  "weight",
  "width",
  "apart",
] as const;
const LARGE = ["size", "wide", "tall"] as const;
const LEAST = 0.2;
const MOST = 2;
export const STRENGTHS = [LEAST, MOST] as const;

const tidy = (v: number): number => Math.round(v * 1e4) / 1e4;

function scaled(pose: Partial<Pose>, by: number): Partial<Pose> {
  const next = { ...pose };
  for (const key of FAR) if (next[key]) next[key] = tidy(next[key] * by);
  for (const key of LARGE)
    if (next[key] !== undefined) next[key] = tidy(Math.max(0, 1 + (next[key] - 1) * by));
  return next;
}

const poseShares = (now: Partial<Pose>, then: Partial<Pose>): number[] =>
  FAR.flatMap((key) => (now[key] && then[key] ? [Math.abs(now[key] / then[key])] : []));

// How far things move, next to the ready-made movement this text began with. There is no such number in
// the text itself, so it is read back from its distances. `null`: nothing that could be stronger.
export function strengthOf(w: WholeWords): number | null {
  const made = MOTIONS.find((m) => m.key === w.motion);
  if (!made) return null;
  const then = whole({ ...(made.words as Omit<Words, "text">), text: "" });
  const all = [
    ...poseShares(w.from, then.from),
    ...w.steps.flatMap((s, i) => poseShares(s.to, then.steps[i]?.to ?? {})),
    ...w.waves.flatMap((v, i) =>
      v.much && then.waves[i]?.much ? [Math.abs(v.much / then.waves[i].much)] : [],
    ),
  ];
  return all.length ? all.reduce((sum, v) => sum + v, 0) / all.length : null;
}

export function withStrength(w: WholeWords, to: number): WordsChange {
  const by = to / Math.max(1e-3, strengthOf(w) ?? 1);
  const change: WordsChange = {
    from: scaled(w.from, by),
    steps: w.steps.map((s) => ({ ...s, to: scaled(s.to, by) })),
  };
  return w.waves.length
    ? { ...change, waves: w.waves.map((v) => ({ ...v, much: tidy(v.much * by) })) }
    : change;
}
