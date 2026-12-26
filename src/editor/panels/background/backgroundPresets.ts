import type { AppearanceSettings, BackgroundSettings, ModeAppearance } from "../../../hud/settings/settings";
import type { NamedColor, Rgb } from "../../controls/Controls";
import type { BackgroundThumb } from "../../../shared/ipc";

export const DEFAULT_BG: BackgroundSettings = {
  kind: "mesh",
  solid: [24, 24, 30],
  mesh: "",
  gradient_mid: null,
  gradient_from: [36, 41, 56],
  gradient_to: [88, 64, 120],
  gradient_angle_deg: 135,
  blur: 0,
  asset: null,
  dim: 0,
};

export const COLOURS: NamedColor[] = [
  { name: "Ink", rgb: [16, 18, 24] },
  { name: "Paper", rgb: [244, 241, 234] },
  { name: "Blue", rgb: [43, 109, 245] },
  { name: "Pine", rgb: [15, 122, 92] },
  { name: "Coral", rgb: [232, 84, 63] },
  { name: "Marigold", rgb: [242, 182, 50] },
  { name: "Sky", rgb: [127, 180, 214] },
  { name: "Umber", rgb: [58, 46, 40] },
];

export type Frame = "full" | "slim" | "floating" | "deep";

export const FRAMES: { id: Frame; label: string; pad: number; radius: number }[] = [
  { id: "full", label: "Full", pad: 0, radius: 0 },
  { id: "slim", label: "Slim", pad: 0.03125, radius: 0.016 },
  { id: "floating", label: "Floating", pad: 0.07, radius: 0.022 },
  { id: "deep", label: "Deep", pad: 0.13, radius: 0.028 },
];

const NEAR = 0.0006;

export const frameOf = (m: ModeAppearance): Frame | null =>
  FRAMES.find((f) => Math.abs(f.pad - m.pad) < NEAR && Math.abs(f.radius - m.screen_radius) < NEAR)?.id ??
  null;

export const withFrame = (app: AppearanceSettings, pad: number, radius: number): AppearanceSettings => ({
  screen: { ...app.screen, pad, screen_radius: radius },
  screen_only: { ...app.screen_only, pad, screen_radius: radius },
  camera: { ...app.camera, pad, screen_radius: radius },
  camera_only: { ...app.camera_only, pad, screen_radius: radius },
  presenter: { ...app.presenter, pad, screen_radius: radius },
});

const same = (a: Rgb | null | undefined, b: Rgb | null | undefined) =>
  a === b || (!!a && !!b && a[0] === b[0] && a[1] === b[1] && a[2] === b[2]);

export function isPreset(t: BackgroundThumb, bg: BackgroundSettings): boolean {
  const g = t.gradient;
  if (!g) return false;
  return (
    same(g.from, bg.gradient_from) &&
    same(g.to, bg.gradient_to) &&
    same(g.mid ?? null, bg.gradient_mid ?? null) &&
    g.angle_deg === bg.gradient_angle_deg
  );
}

export const gradientCss = (from: Rgb, mid: Rgb | null | undefined, to: Rgb, angle: number): string =>
  `linear-gradient(${angle}deg, ${[from, mid, to]
    .filter((c): c is Rgb => !!c)
    .map((c) => `rgb(${c.join(" ")})`)
    .join(", ")})`;
