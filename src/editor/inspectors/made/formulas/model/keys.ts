import type { FormulaKey, Part } from "../../../../../shared/made/types";
import { isSheets } from "../../../../../shared/made/made";

export const FORMULAS = "made-formulas";

// One thing a part can work out. `first` is a formula that leaves it as it is, to begin with.
export interface Key {
  key: FormulaKey;
  label: string;
  says: string;
  first: string;
}
type Row = readonly [key: FormulaKey, label: string, says: string, first: string];
const keys = (rows: readonly Row[]): readonly Key[] =>
  rows.map(([key, label, says, first]) => ({ key, label, says, first }));

const OWN: Row = ["with", "Own steps", "a = x * 2; b = a + 1", "a = 1"];
const PAINT: readonly Row[] = [
  ["red", "Red", "0 to 1", "red"],
  ["green", "Green", "0 to 1", "green"],
  ["blue", "Blue", "0 to 1", "blue"],
  ["gain", "Brightness", "1 is as it is", "1"],
  ["lift", "Lift", "Added light, 0 is none", "0"],
  ["tone", "Which colour", "0 the first, 1 the last", "0"],
  ["paint", "Paint over", "How much it covers, 0 to 1", "0"],
  ["glow", "Glow", "How much light is added", "0"],
  ["show", "Shown", "How much is seen, 0 to 1", "1"],
];

export const PIXEL_KEYS = keys([
  OWN,
  ["x", "From across", "Where it comes from", "x"],
  ["y", "From down", "Where it comes from", "y"],
  ["next", "Next clip", "How much is there, 0 to 1", "k"],
  ["x2", "Next, across", "Where it comes from", "x"],
  ["y2", "Next, down", "Where it comes from", "y"],
  ["smear_x", "Smear across", "How long it is drawn out", "0"],
  ["smear_y", "Smear down", "How long it is drawn out", "0"],
  ["split_x", "Split across", "Red and blue drift apart", "0"],
  ["split_y", "Split down", "Red and blue drift apart", "0"],
  ["blur", "Blur", "How soft it is", "0"],
  ["high", "Surface", "Height, like glass on top", "0"],
  ["bend", "Bend", "How much it bends", "0"],
  ["shine", "Shine", "How much light it catches", "0"],
  ["ago", "Seconds ago", "How old the picture is", "0"],
  ["still", "Moment", "1 is the first one, 0 is now", "0"],
  ["daub", "Brush", "How large its strokes are", "0"],
  ["clean", "Smooth edges", "1 draws each pixel from four", "1"],
  ...PAINT,
]);

export const SHEET_KEYS = keys([
  OWN,
  ["x", "Across", "Of each corner, fx is flat", "fx"],
  ["y", "Down", "Of each corner, fy is flat", "fy"],
  ["z", "Away", "How far back each corner is", "0"],
  ["pu", "Picture across", "What lies there, 0 to 1", "u"],
  ["pv", "Picture down", "What lies there, 0 to 1", "v"],
  ["wide", "Width", "In picture heights", "ww"],
  ["high", "Height", "In picture heights", "wh"],
  ["turn_x", "Tip over", "In degrees, over its top", "0"],
  ["turn_y", "Turn aside", "In degrees, around its side", "0"],
  ["turn_z", "Turn", "In degrees, like a wheel", "0"],
  ["move_x", "Move across", "In picture heights", "0"],
  ["move_y", "Move down", "In picture heights", "0"],
  ["move_z", "Move away", "In picture heights", "0"],
  ["grow", "Size", "1 is as it is", "1"],
  ["corner", "Round corners", "In picture heights", "wr"],
  ["lit", "Light and shade", "0 is none", "1"],
  ["gloss", "Gloss", "0 is none", "0.3"],
  ["shadow", "Shadow", "How dark it is, 0 to 1", "0.5"],
  ["blur", "Blur", "How soft it is", "0"],
  ...PAINT,
]);

export const FLASH: Omit<Key, "key"> & { key: "flash" } = {
  key: "flash",
  label: "Flash",
  says: "Its light, 0 to 1. Three a second at most",
  first: "0",
};

const ONLY_CUT: readonly FormulaKey[] = ["next", "x2", "y2"];
export function keysOf(p: Part, cut: boolean): readonly Key[] {
  if (isSheets(p)) return SHEET_KEYS;
  return cut ? PIXEL_KEYS : PIXEL_KEYS.filter((k) => !ONLY_CUT.includes(k.key));
}

// The names a slider cannot take, because a formula already knows them.
export const BY_ITSELF: readonly string[] = ["pi", "tau", "atan2", "lerp"];
