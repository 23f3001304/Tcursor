import { STYLES, type GraphicStyle } from "../ready";
import type { Art, ArtChange, Fill } from "../types";
import { plainName } from "./parts";

// What a graphic wears when it names no style (`FIRST` in `ready/styles`).
const FIRST = STYLES[0];

export const styleOf = (key: string | undefined): GraphicStyle => STYLES.find((s) => s.key === key) ?? FIRST;

export interface NamedTone {
  key: string;
  label: string;
}

const named = (key: string, label: string): NamedTone => ({ key, label });

// Those that show most, and the rest.
export const FIRST_TONES = [
  named("accent", "First"),
  named("second", "Second"),
  named("third", "Third"),
  named("fourth", "Fourth"),
];
export const MORE_TONES = [
  named("ink", "Text"),
  named("quiet", "Quiet text"),
  named("ground", "Background"),
  named("card", "Cards"),
  named("line", "Thin lines"),
  named("rest", "The other rows"),
  named("good", "Good"),
  named("bad", "Bad"),
];

export const ownTones = (art: Art): NamedTone[] => {
  const known = Object.keys(FIRST.tones);
  return Object.keys(art.tones ?? {}).flatMap((k) => (known.includes(k) ? [] : named(k, plainName(k))));
};

const HEX = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i;

function whole(hex: string): string {
  const [, digits] = HEX.exec(hex)!;
  return digits.length === 6 ? hex.toLowerCase() : `#${[...digits].map((d) => d + d).join("")}`.toLowerCase();
}

// The colour a name stands for: "accent", "#f0512f", "accent/0.4" or "accent>ink/0.3". What it is mixed with is
// left out, so this is only for showing which colour it is.
export function hexOf(art: Pick<Art, "style" | "tones">, tone: string, deep = 0): string | null {
  const [said] = tone.split(/[/>]/);
  if (HEX.test(said)) return whole(said);
  const next = art.tones?.[said] ?? styleOf(art.style).tones[said];
  return next && deep < 4 ? hexOf(art, next, deep + 1) : null;
}

export const fillTone = (fill: Fill | undefined): string | null =>
  fill === undefined ? null : typeof fill === "string" ? fill : (fill.tones[0] ?? null);

const ofStyle = (art: Art) => Object.keys(art.tones ?? {}).filter((k) => k in FIRST.tones);

export const hasOwnTones = (art: Art): boolean => !!art.font || ofStyle(art).length > 0;

// Back to what the style brings. A colour that only this drawing knows has to stay, its parts use the name.
export function plainTones(art: Art): ArtChange {
  return { font: null, tones: Object.fromEntries(ofStyle(art).map((k) => [k, null])) };
}
