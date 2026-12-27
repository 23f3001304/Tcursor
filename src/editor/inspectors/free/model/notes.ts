import type { WholeWords } from "../../../../shared/words/types";
import type { Slot } from "../formula/formulas";

const MOST_NAMED = 2;

// What a closed fold says about itself, so nothing that is in use is out of sight.
export function inUse(names: readonly (string | false | null | undefined)[]): string {
  const on = names.filter((n): n is string => !!n);
  if (on.length <= MOST_NAMED) return on.join(", ");
  return `${on.length} in use`;
}

export const surfaceNote = ({ ink }: WholeWords): string =>
  inUse([
    ink.shine > 0 && "Shine",
    ink.stuff.bevel > 0 && "Bevel",
    ink.stuff.gloss > 0 && "Gloss",
    ink.stuff.metal > 0 && "Metal",
  ]);

export const behindNote = ({ back, behind }: WholeWords): string =>
  inUse([
    back.kind !== "none" && (back.kind === "accent" || back.kind === "under" ? "Marker" : "Plate"),
    behind.tone && "Flat ground",
    !behind.tone && behind.dark > 0 && "Dark",
    !behind.tone && behind.soft > 0 && "Soft",
    !behind.tone && behind.back > 0 && "Back",
  ]);

export const echoNote = ({ echo, trail }: WholeWords): string =>
  inUse([echo.many > 0 && `${echo.many} ${echo.many === 1 ? "copy" : "copies"}`, trail > 0 && "Trail"]);

export const accentNote = ({ accent }: WholeWords): string =>
  inUse([
    accent.tones.length > 0 && "Colour",
    accent.font !== null && "Letters",
    (accent.weight ?? accent.width ?? accent.slant) !== null && "Weight",
    accent.size !== 1 && "Size",
    accent.hollow !== null && "Fill",
    !!accent.stuff?.look && "Texture",
  ]);

export const colourNote = ({ ink }: WholeWords): string =>
  inUse([
    ink.hollow && "Hollow",
    ink.flow !== 0 && "Moving",
    (ink.rim_tone ?? ink.glow_tone ?? ink.deep_tone) !== null && "Own",
  ]);

export const formulaNote = (w: WholeWords, slots: readonly Slot[]): string =>
  inUse(slots.filter((s) => s.now(w).trim()).map((s) => s.label));
