import type { ClickFxSettings, SpotlightMode } from "../../../hud/settings/settings";
import type { EffectRegion } from "../../../shared/edit";
import type { NamedColor } from "../../controls/Controls";
import type { PatchOf } from "../parts/item";

export interface SpotlightLook {
  mode: SpotlightMode;
  dim: number;
  radius: number;
  feather: number;
}

export const LOOKS: { value: SpotlightMode; label: string; title: string }[] = [
  { value: "classic", label: "Classic", title: "A clear circle, the rest goes dark" },
  { value: "blur", label: "Blur", title: "The rest goes soft as well as dark" },
  { value: "halo", label: "Halo", title: "A coloured ring around the circle" },
  { value: "breathing", label: "Breathing", title: "The circle grows and shrinks slowly" },
  { value: "nebula", label: "Nebula", title: "Coloured clouds in the dark" },
  { value: "vignette", label: "Vignette", title: "Only the edges of the picture go dark" },
];

export const GLOWS: NamedColor[] = [
  { name: "Violet", rgb: [130, 90, 255] },
  { name: "Blue", rgb: [59, 130, 246] },
  { name: "Green", rgb: [34, 197, 94] },
  { name: "Red", rgb: [239, 68, 68] },
  { name: "Yellow", rgb: [250, 204, 21] },
];
export const hasGlow = (mode: SpotlightMode) => mode === "halo" || mode === "nebula";

const isLook = (v: string | undefined): v is SpotlightMode => LOOKS.some((l) => l.value === v);

export const usualLook = (fx: ClickFxSettings): SpotlightLook => ({
  mode: fx.spotlight_mode,
  dim: fx.spotlight_dim,
  radius: fx.spotlight_radius,
  feather: fx.spotlight_feather,
});

export function lookOf(e: EffectRegion, fx: ClickFxSettings): SpotlightLook {
  const usual = usualLook(fx);
  return {
    mode: isLook(e.mode) ? e.mode : usual.mode,
    dim: e.dim ?? usual.dim,
    radius: e.radius ?? usual.radius,
    feather: e.feather ?? usual.feather,
  };
}

const EPS = 0.002;
export function sameLook(a: SpotlightLook, b: SpotlightLook): boolean {
  return (
    a.mode === b.mode && (["dim", "radius", "feather"] as const).every((k) => Math.abs(a[k] - b[k]) < EPS)
  );
}

export const USE_USUAL: PatchOf<"update_effect"> = { mode: "global", dim: -1, radius: -1, feather: -1 };

export const asUsual = (l: SpotlightLook): Partial<ClickFxSettings> => ({
  spotlight_mode: l.mode,
  spotlight_dim: l.dim,
  spotlight_radius: l.radius,
  spotlight_feather: l.feather,
});
