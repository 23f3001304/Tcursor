import type { Look, LookValue } from "../looks/types";
import type { Knob, Made, MadeChange, On, Part, Pixels, Sheets } from "./types";

export const MAX_KNOBS = 8;
export const MAX_TONES = 6;
export const MAX_PARTS = 6;
export const MOST_SHEETS = 400;
export const MAX_NAME = 40;
export const MAX_LONG = 4000;
export const MOST_PAST = 3;
export const MAX_CHOICES = 8;

const KINDS: readonly On[] = ["picture", "window", "cut", "space"];
const PREFIX = "made-";

export const lookOf = (on: On): string => PREFIX + on;
export const onOf = (look: string): On | undefined => KINDS.find((on) => lookOf(on) === look);
// Whether a look is an effect of its own, which the catalogue only knows by the place it lies on.
export const isMade = (look: string): boolean => onOf(look) !== undefined;

// The most letters a word of an effect has.
export const MAX_WORD = 16;

const PLAIN: Required<Omit<Made, "like">> = {
  name: "My effect",
  say: "",
  on: "picture",
  knobs: [],
  tones: [],
  come: 0.5,
  go: 0.5,
  ease: "smooth",
  fps: 0,
  ground: 1,
  word: null,
  past: 0,
  flash: "",
  parts: [],
};

export type WholeMade = Required<Omit<Made, "like">> & Pick<Made, "like">;

// With everything written down, also what is as usual, so that it takes the place of all that was there.
export function wholeMade(m: MadeChange): WholeMade {
  const given = Object.entries(m).filter(([, v]) => v !== null && v !== undefined);
  return { ...PLAIN, ...(Object.fromEntries(given) as Partial<Made>) };
}

export const isSheets = (p: Part): p is { sheets: Sheets } => "sheets" in p;
export const bodyOf = (p: Part): Pixels | Sheets => (isSheets(p) ? p.sheets : p.pixels);
export const withBody = (p: Part, change: Pixels | Sheets): Part =>
  isSheets(p) ? { sheets: { ...p.sheets, ...change } } : { pixels: { ...p.pixels, ...change } };

export const onWords = (m: Pick<Made, "parts">): boolean =>
  m.parts.some((p) => (isSheets(p) ? p.sheets.of === "words" : !!p.pixels.words));

const CHOICES = new Set(["beyond", "of", "under"]);
export const formulasOf = (m: Pick<Made, "parts">): string[] =>
  m.parts.flatMap((p) =>
    Object.entries(bodyOf(p)).flatMap(([key, v]) => (typeof v === "string" && !CHOICES.has(key) ? v : [])),
  );

export function usesName(m: Pick<Made, "parts"> | undefined, ...names: string[]): boolean {
  const said = new RegExp(`\\b(${names.join("|")})\\b`);
  return !!m && formulasOf(m).some((f) => said.test(f));
}
// Whether it hides the picture behind a flat colour of its own.
export const hasGround = (m: Pick<Made, "parts">): boolean =>
  m.parts.some((p) => isSheets(p) && p.sheets.under === "tone");
export const usesStrength = (m: Made | undefined): boolean => usesName(m, "s");
// A word of its own is the place it is about.
export const usesPlace = (m: Made | undefined): boolean =>
  !m?.word && usesName(m, "ax", "ay", "aw", "ah", "near");
export const usesStills = (m: Made): boolean =>
  m.parts.some((p) => (isSheets(p) ? p.sheets.of === "stills" : !!p.pixels.still));
export const looksBack = (m: Made): boolean =>
  !!m.past || m.parts.some((p) => !isSheets(p) && !!p.pixels.ago) || usesName(m, "past_\\w+");
export const usesTones = (m: Made): boolean =>
  !!m.tones?.length ||
  m.parts.some((p) => !!bodyOf(p).paint || !!bodyOf(p).glow) ||
  m.parts.some((p) => isSheets(p) && (p.sheets.of === "tones" || p.sheets.under === "tone"));

type Set = Record<string, LookValue> | undefined;
export function knobNow(k: Knob, set: Set): number {
  const v = set?.[k.key];
  return typeof v === "number" ? Math.max(k.from, Math.min(k.to, v)) : k.at;
}

// The effect as it is on this block: what its sliders are set to is what they begin with.
export const asItIs = (m: Made, set: Set): WholeMade => {
  const all = wholeMade(m);
  return { ...all, knobs: all.knobs.map((k) => ({ ...k, at: knobNow(k, set) })) };
};

const USUAL: Record<string, unknown> = {
  of: "window",
  under: "picture",
  many: 1,
  eye: 30,
  beyond: "stretch",
};
const isUsual = ([key, v]: [string, unknown]) =>
  v === "" || v === false || v === USUAL[key] || (key === "cells" && String(v) === "1,1");
const inOrder = (o: object) =>
  Object.entries(o)
    .filter((e) => !isUsual(e))
    .sort(([a], [b]) => (a < b ? -1 : 1));
export function sameMade(a: MadeChange, b: MadeChange): boolean {
  const [x, y] = [a, b].map((m) => {
    const { parts, knobs, ...rest } = wholeMade(m);
    return JSON.stringify([
      inOrder(rest),
      knobs.map(inOrder),
      parts.map((p) => [isSheets(p), inOrder(bodyOf(p))]),
    ]);
  });
  return x === y;
}

export const nameOf = (k: Pick<Look, "made">): string => k.made?.name.trim() ?? "";
