import type { Ease } from "../words/kinds/names";

export type On = "picture" | "window" | "cut" | "space";
export type Beyond = "stretch" | "mirror" | "repeat" | "nothing";
export type Of = "window" | "picture" | "next" | "stills" | "words" | "tones";
export type Under = "picture" | "next" | "tone";

type Paint = "red" | "green" | "blue" | "gain" | "lift" | "tone" | "paint" | "glow" | "show" | "blur";
export type PixelKey =
  | Paint
  | "with"
  | "x"
  | "y"
  | "x2"
  | "y2"
  | "next"
  | "smear_x"
  | "smear_y"
  | "split_x"
  | "split_y"
  | "high"
  | "bend"
  | "shine"
  | "ago"
  | "still"
  | "daub"
  | "clean";
export type SheetKey =
  | Paint
  | "with"
  | "x"
  | "y"
  | "z"
  | "pu"
  | "pv"
  | "wide"
  | "high"
  | "turn_x"
  | "turn_y"
  | "turn_z"
  | "move_x"
  | "move_y"
  | "move_z"
  | "grow"
  | "corner"
  | "lit"
  | "gloss"
  | "shadow";
export type FormulaKey = PixelKey | SheetKey;

export type Pixels = Partial<Record<PixelKey, string>> & { words?: boolean; beyond?: Beyond };
export type Sheets = Partial<Record<SheetKey, string>> & {
  of?: Of;
  under?: Under;
  many?: number;
  cells?: [across: number, down: number];
  wrap?: boolean;
  glass?: boolean;
  eye?: number;
};
export type Part = { pixels: Pixels } | { sheets: Sheets };

// A slider of an effect. Its formulas know the value by `key`.
export interface Knob {
  key: string;
  name: string;
  from: number;
  to: number;
  at: number;
  // The names of a choice instead of a slider: its value is 0 for the first of them.
  names?: string[];
}

// A word whose letters the formulas of an effect use as shapes.
export interface Word {
  text: string;
  font: string;
  weight: number;
}

// An effect somebody wrote: a person, the AI, or a ready-made one that was opened. The engine leaves out
// what is as usual.
export interface Made {
  like?: string;
  name: string;
  say?: string;
  on: On;
  knobs?: Knob[];
  tones?: string[];
  come: number;
  go: number;
  ease: Ease;
  fps?: number;
  // How much there is of the flat ground that some effects lay under their sheets.
  ground?: number;
  word?: Word | null;
  // How many seconds back its formulas may look.
  past?: number;
  // The formula of its flashes, which the engine keeps to three in a second.
  flash?: string;
  parts: Part[];
}

// Laid over an effect: a list takes the place of the old one, `null` puts something back, and `like` begins
// again from a ready-made one. A part of the word leaves the rest of it as it is.
export type MadeChange = { [K in keyof Omit<Made, "word">]?: Made[K] | null } & {
  word?: Partial<Word> | null;
};
