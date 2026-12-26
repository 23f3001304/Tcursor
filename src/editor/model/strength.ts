import type { EffectKind } from "../../shared/edit";

export const STRENGTH_RANGE = [0.004, 0.12] as const;
export const DIM_RANGE = [0.2, 0.9] as const;
export const DEFAULT_STRENGTH = { blur: 0.02, pixelate: 0.018 };

const [WEAK, STRONG] = STRENGTH_RANGE;
const round = (v: number) => Math.round(v * 1000) / 1000;

export const hides = (kind: EffectKind): kind is "blur" | "pixelate" =>
  kind === "blur" || kind === "pixelate";

export function strengthShare(v: number): number {
  const held = Math.max(WEAK, Math.min(STRONG, v));
  return Math.round((100 * Math.log(held / WEAK)) / Math.log(STRONG / WEAK));
}

export const strengthOf = (share: number): number => round(WEAK * (STRONG / WEAK) ** (share / 100));
