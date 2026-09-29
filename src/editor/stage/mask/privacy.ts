import type { EffectRegion } from "../../../shared/edit";
import {
  blurSigmaFor,
  DEFAULT_BLUR,
  DEFAULT_MASK_FEATHER,
  DEFAULT_MASK_ROUNDNESS,
  DEFAULT_PIXEL,
} from "./maskPreview";

export interface PrivacyMask {
  rect: [number, number, number, number];
  pixelate: boolean;
  strength: number;
  k: number;
  roundness: number;
  feather: number;
}

export interface PrivacyPx {
  mn: [number, number];
  mx: [number, number];
  r: number;
  featherPx: number;
  sigma: number;
  cell: number;
  pixelate: boolean;
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

export function privacyStrength(e: EffectRegion, ms: number): number {
  const ramp = (d: number, len: number) => (len > 0 ? clamp01(1 - d / len) : 0);
  if (ms < e.start_ms) return ramp(e.start_ms - ms, e.fade_in_ms);
  if (ms < e.end_ms) return 1;
  return ramp(ms - e.end_ms, e.fade_out_ms);
}

export function privacyAt(effects: EffectRegion[], ms: number): PrivacyMask[] {
  return effects
    .map((e, i) => ({ e, i }))
    .filter(({ e }) => (e.kind === "blur" || e.kind === "pixelate") && e.rect)
    .sort((a, b) => a.e.layer - b.e.layer || a.i - b.i)
    .map(({ e }) => one(e, privacyStrength(e, ms)))
    .filter((m): m is PrivacyMask => m !== null);
}

function one(e: EffectRegion, k: number): PrivacyMask | null {
  const r = e.rect;
  if (!r || k <= 0) return null;
  const rect: [number, number, number, number] = [
    clamp01(r[0]),
    clamp01(r[1]),
    clamp01(r[0] + r[2]),
    clamp01(r[1] + r[3]),
  ];
  if (rect[2] <= rect[0] || rect[3] <= rect[1]) return null;
  const pixelate = e.kind === "pixelate";
  return {
    rect,
    pixelate,
    strength: Math.min(0.12, Math.max(0.002, e.strength ?? (pixelate ? DEFAULT_PIXEL : DEFAULT_BLUR))),
    k,
    roundness: Math.min(0.5, Math.max(0, e.roundness ?? DEFAULT_MASK_ROUNDNESS)),
    feather: Math.max(0, e.feather ?? DEFAULT_MASK_FEATHER),
  };
}

export function privacyPx(m: PrivacyMask, vw: number, vh: number): PrivacyPx | null {
  const mn: [number, number] = [m.rect[0] * vw, m.rect[1] * vh];
  const mx: [number, number] = [m.rect[2] * vw, m.rect[3] * vh];
  const short = Math.min(mx[0] - mn[0], mx[1] - mn[1]);
  if (short < 1) return null;
  const [r, featherPx] = [short * m.roundness, vh * m.feather];
  const past = r + featherPx + 1;
  [vw, vh].forEach((size, i) => {
    if (mn[i] <= 1) mn[i] = -past;
    if (mx[i] >= size - 1) mx[i] = size + past;
  });
  const full = vh * m.strength;
  const radius = Math.round(full * m.k);
  return {
    mn,
    mx,
    r,
    featherPx,
    sigma: !m.pixelate && radius >= 1 ? blurSigmaFor(radius) : 0,
    cell: 1 + Math.max(0, full - 1) * m.k,
    pixelate: m.pixelate,
  };
}
