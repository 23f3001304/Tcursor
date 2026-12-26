import { keysToString, parseKeys } from "./keys";

export interface MotionPreset {
  id: "snappy" | "soft" | "cinematic" | "mechanical" | "bouncy";
  name: string;
  easing: string;
  easing_out: string;
  feel: string;
}

export const PRESETS: MotionPreset[] = [
  {
    id: "snappy",
    name: "Snappy",
    easing: "keys(0 0 0 0 0.1 0.7 b,1 1 -0.4 0 0 0 b)",
    easing_out: "keys(0 0 0 0 0.1 0.7 b,1 1 -0.4 0 0 0 b)",
    feel: "Leaves fast, lands softly",
  },
  {
    id: "soft",
    name: "Smooth",
    easing: "smooth",
    easing_out: "smooth",
    feel: "Eases in and out",
  },
  {
    id: "cinematic",
    name: "Calm",
    easing: "keys(0 0 0 0 0.45 0 b,1 1 -0.25 0 0 0 b)",
    easing_out: "keys(0 0 0 0 0.15 -0.06 b,1 1 -0.4 0 0 0 b)",
    feel: "Starts slowly and takes a long time to settle",
  },
  {
    id: "mechanical",
    name: "Steady",
    easing: "keys(0 0 0 0 0 0 l,0.85 1 0 0 0 0 h,1 1 0 0 0 0 l)",
    easing_out: "keys(0 0 0 0 0 0 l,0.85 1 0 0 0 0 h,1 1 0 0 0 0 l)",
    feel: "One even speed from start to end",
  },
  {
    id: "bouncy",
    name: "Bouncy",
    easing: "spring(140,7,1)",
    easing_out: "spring(140,7,1)",
    feel: "Goes a little too far, then settles",
  },
];

const canonical = (s: string): string => {
  const k = parseKeys(s);
  if (k) return keysToString(k);
  const m = /^spring\(\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)$/.exec(s.trim());
  if (!m) return s.trim();
  const n = (v: string | undefined, dflt: number) => (v === undefined ? dflt : Number(v)).toFixed(3);
  return `spring(${n(m[1], 0)},${n(m[2], 0)},${n(m[3], 1)})`;
};

export function presetOf(
  easing: string,
  easingOut: string | null | undefined,
): MotionPreset["id"] | "custom" {
  const i = canonical(easing);
  const o = easingOut ? canonical(easingOut) : i;
  return PRESETS.find((p) => canonical(p.easing) === i && canonical(p.easing_out) === o)?.id ?? "custom";
}

export function presetPatch(id: string): { easing: string; easing_out: string } {
  const p = PRESETS.find((x) => x.id === id) ?? PRESETS.find((x) => x.id === "soft")!;
  return { easing: p.easing, easing_out: p.easing_out };
}
