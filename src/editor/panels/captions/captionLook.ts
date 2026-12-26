import type { NamedColor } from "../../controls/Controls";
import type { CaptionAnim, CaptionSize, CaptionStyle } from "../../../hud/settings/settings";

export const DEFAULT_CAPTION_STYLE: CaptionStyle = {
  enabled: true,
  position: "bottom",
  size: "m",
  pill: true,
  highlight: true,
  model: "base.en",
  language: "en",
  font_pct: 0,
  text_color: [255, 255, 255],
  highlight_color: null,
  pill_color: [0, 0, 0],
  pill_alpha: 62,
  animation: "fade",
  animation_ms: 120,
};

export type CaptionLook = "box" | "plain" | "word";

export const lookOf = (s: CaptionStyle): CaptionLook => (s.highlight ? "word" : s.pill ? "box" : "plain");

export const LOOK_PARTS: Record<CaptionLook, Pick<CaptionStyle, "pill" | "highlight">> = {
  box: { pill: true, highlight: false },
  plain: { pill: false, highlight: false },
  word: { pill: true, highlight: true },
};

export const SIZE_RUNG_PCT: Record<CaptionSize, number> = { s: 3.0, m: 3.8, l: 4.8 };

export const LINE_PCT_MIN = 2.0;
export const LINE_PCT_MAX = 6.0;
export const LINE_PCT_STEP = 0.1;

export const ANIM_MS_MAX = 600;
export const ANIM_MS_STEP = 20;

export const captionLinePct = (s: CaptionStyle): number =>
  s.font_pct > 0 ? s.font_pct : SIZE_RUNG_PCT[s.size];

export const ANIMATIONS: { value: CaptionAnim; label: string; title: string }[] = [
  { value: "none", label: "None", title: "The line appears and goes with no animation." },
  { value: "fade", label: "Fade", title: "The line fades in, and fades out again." },
  { value: "rise", label: "Rise", title: "The line fades in while drifting up into place." },
  { value: "pop", label: "Pop", title: "The line fades in while growing to full size." },
  {
    value: "words",
    label: "Words",
    title: "Each word appears as you say it. Fades instead when the line has no word timings.",
  },
];

export const TEXT_COLORS: NamedColor[] = [
  { name: "White", rgb: [255, 255, 255] },
  { name: "Warm white", rgb: [245, 238, 224] },
  { name: "Yellow", rgb: [250, 204, 21] },
  { name: "Cyan", rgb: [103, 232, 249] },
];

export const HIGHLIGHT_COLORS: NamedColor[] = [
  { name: "Yellow", rgb: [250, 204, 21] },
  { name: "Green", rgb: [74, 222, 128] },
  { name: "Blue", rgb: [96, 165, 250] },
  { name: "Red", rgb: [248, 113, 113] },
];

export const PILL_COLORS: NamedColor[] = [
  { name: "Black", rgb: [0, 0, 0] },
  { name: "Deep navy", rgb: [16, 24, 44] },
  { name: "White", rgb: [255, 255, 255] },
];
