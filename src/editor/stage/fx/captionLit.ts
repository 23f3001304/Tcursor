import type { CaptionStyle } from "../../../hud/settings/settings";

type Rgb = [number, number, number];

const ENOUGH = 4.5;
// It goes at most half way to white or black, or it would look like the other words.
const STEPS = 10;
const WAY = 0.5;

function bright(c: Rgb): number {
  const line = (v: number) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4);
  return 0.2126 * line(c[0]) + 0.7152 * line(c[1]) + 0.0722 * line(c[2]);
}

function contrast(a: Rgb, b: Rgb): number {
  const [x, y] = [bright(a), bright(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const blend = (a: Rgb, b: number, k: number) => a.map((v) => Math.round(v * (1 - k) + b * k)) as Rgb;

export function litColor(style: CaptionStyle, accent: Rgb): Rgb {
  if (style.highlight_color) return style.highlight_color;
  if (!style.pill) return accent;
  const own = style.pill_color;
  // The worst that can lie under a see-through box is what looks like the words on it.
  const to = contrast([255, 255, 255], own) > contrast([0, 0, 0], own) ? 255 : 0;
  const on = blend(own, to, 1 - style.pill_alpha / 100);
  for (let i = 0; i <= STEPS; i++) {
    const c = blend(accent, to, (WAY * i) / STEPS);
    if (contrast(c, on) >= ENOUGH) return c;
  }
  return blend(accent, to, WAY);
}
