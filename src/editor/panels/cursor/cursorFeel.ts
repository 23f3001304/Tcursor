import type { CursorSettings } from "../../../hud/settings/settings";

export const DEFAULT_CURSOR_SETTINGS: CursorSettings = {
  style: "system",
  size: 1.0,
  smoothness: 0.6,
  path_idealize: 0.0,
  motion_blur: 0.35,
  tilt: 0.35,
  click_bounce: true,
  bounce_intensity: 0.5,
  pack: "default",
  back: "none",
};

export type Feel = "natural" | "smooth" | "cinematic";

type FeelParts = Pick<CursorSettings, "smoothness" | "path_idealize" | "motion_blur" | "tilt">;

export const FEELS: Record<Feel, FeelParts> = {
  natural: { smoothness: 0, path_idealize: 0, motion_blur: 0, tilt: 0 },
  smooth: { smoothness: 0.6, path_idealize: 0, motion_blur: 0.35, tilt: 0.35 },
  cinematic: { smoothness: 0.9, path_idealize: 0.7, motion_blur: 0.6, tilt: 0.55 },
};

const NEAR = 0.001;

export function feelOf(s: CursorSettings): Feel | null {
  const keys = Object.keys(FEELS.smooth) as (keyof FeelParts)[];
  const fits = (f: FeelParts) => keys.every((k) => Math.abs(f[k] - s[k]) < NEAR);
  return (Object.keys(FEELS) as Feel[]).find((f) => fits(FEELS[f])) ?? null;
}

export const bounceOf = (s: CursorSettings): number => (s.click_bounce ? s.bounce_intensity : 0);

export const withBounce = (s: CursorSettings, v: number): CursorSettings =>
  v > 0 ? { ...s, click_bounce: true, bounce_intensity: v } : { ...s, click_bounce: false };
