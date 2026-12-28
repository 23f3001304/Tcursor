import { bodyOf, isSheets, withBody } from "../../../../../shared/made/made";
import {
  LOOKING,
  MADE_FUNCTIONS,
  PIXEL_NAMES,
  SHEET_NAMES,
  WORD_NAMES,
} from "../../../../../shared/made/names";
import type { FormulaKey, Knob, Made, Part } from "../../../../../shared/made/types";
import { whyNot } from "../../../free/formula/formulas";
import { BY_ITSELF } from "./keys";

// What the fold edits: the parts with their formulas, and the sliders these know by name.
export interface Body {
  parts: Part[];
  knobs: Knob[];
}
// Where something is written: a formula of a part, or the short name of a slider.
export interface Slot {
  part: number | "knob";
  key: string;
}
export interface Wrong {
  at: Slot;
  why: string;
}

export const bodyIn = (m: Pick<Made, "parts" | "knobs">): Body => ({ parts: m.parts, knobs: m.knobs ?? [] });
export const said = (b: Body): string => JSON.stringify([b.parts, b.knobs]);
export const isAt = (w: Wrong | null, part: Slot["part"], key: string): boolean =>
  w?.at.part === part && w.at.key === key;

export const formulaOf = (p: Part, key: FormulaKey): string | undefined =>
  (bodyOf(p) as Partial<Record<FormulaKey, string>>)[key];

const swap = <T>(all: readonly T[], at: number, next: T): T[] => all.map((v, i) => (i === at ? next : v));
export const withPart = (b: Body, at: number, next: Part): Body => ({ ...b, parts: swap(b.parts, at, next) });
export const withoutPart = (b: Body, at: number): Body => ({
  ...b,
  parts: b.parts.filter((_, i) => i !== at),
});
export const withFormula = (b: Body, at: number, key: FormulaKey, text: string | undefined): Body =>
  withPart(b, at, withBody(b.parts[at], { [key]: text }));

export const withKnob = (b: Body, at: number, change: Partial<Knob>): Body => ({
  ...b,
  knobs: swap(b.knobs, at, { ...b.knobs[at], ...change }),
});
export const withoutKnob = (b: Body, at: number): Body => ({
  ...b,
  knobs: b.knobs.filter((_, i) => i !== at),
});

export function addKnob(b: Body): Body {
  const used = new Set(b.knobs.map((k) => k.key));
  let n = 1;
  while (used.has(`slider${n}`)) n += 1;
  return { ...b, knobs: [...b.knobs, { key: `slider${n}`, name: `Slider ${n}`, from: 0, to: 1, at: 0.5 }] };
}

const NOT_FORMULAS = ["of", "under", "beyond"];
// The formulas go on meaning the same slider when its short name changes.
export function renameKnob(b: Body, at: number, key: string): Body {
  const old = new RegExp(`\\b${b.knobs[at].key}\\b`, "g");
  const inPart = (p: Part): Part => {
    const next = Object.entries(bodyOf(p)).map(([k, v]) => [
      k,
      typeof v === "string" && !NOT_FORMULAS.includes(k) ? v.replace(old, key) : v,
    ]);
    return withBody(p, Object.fromEntries(next) as Partial<Record<FormulaKey, string>>);
  };
  return withKnob({ ...b, parts: b.parts.map(inPart) }, at, { key });
}

const GIVEN = new Set([
  ...BY_ITSELF,
  ...[...PIXEL_NAMES, ...SHEET_NAMES, WORD_NAMES].flatMap((g) => g.names.map(([name]) => name)),
  ...[...MADE_FUNCTIONS, ...LOOKING].map((f) => f.split("(")[0]),
]);
const STEP = /(?:^|;)\s*(\w+)\s*=/g;
export function keyError(key: string, b: Body, at: number): string {
  if (!/^[A-Za-z]\w{0,19}$/.test(key)) return "Use up to 20 letters and digits, with a letter first.";
  const steps = b.parts.flatMap((p) => [...(formulaOf(p, "with") ?? "").matchAll(STEP)].map((m) => m[1]));
  const taken = GIVEN.has(key) || steps.includes(key) || b.knobs.some((k, i) => i !== at && k.key === key);
  return taken ? `"${key}" already means something else.` : "";
}

const WHERE = /^The formula "(\w+)" of part (\d+) /;
const NAMES = /( is not known here)\..*$/s;

// The engine says which formula it could not read, which is not always the one that was typed in.
export function wrongOf(error: unknown, typed: Slot): Wrong {
  const text = String(error instanceof Error ? error.message : error).replace(/^Error:\s*/, "");
  const at = WHERE.exec(text);
  const why = whyNot(text).replace(NAMES, "$1.");
  return { at: at ? { part: Number(at[2]) - 1, key: at[1] } : typed, why };
}

// Its own steps are kept in one line and shown one below the other.
export const inLines = (text: string): string =>
  text
    .split(/\s*;\s*/)
    .join(";\n")
    .trim();
export const inOneLine = (text: string): string => text.replace(/\s*\n\s*/g, " ").trim();

export const newPart = (sheets: boolean): Part =>
  sheets
    ? { sheets: { of: "window", many: 1, cells: [1, 1], eye: 30, turn_y: "p * 15" } }
    : { pixels: { gain: "1" } };
export const nameOfPart = (p: Part): string => (isSheets(p) ? "Sheets in space" : "Every point");
