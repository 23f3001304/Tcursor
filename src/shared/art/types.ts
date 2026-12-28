// A drawing as the engine keeps it (`src-tauri/src/edit/art`). Only what is not as usual is there.

export type Ease = string;

// Seconds after the drawing begins, or words of the narration with the seconds they came to: "clicks = 2.4".
export type When = number | string;
// A value that stands still, a formula, or keys: a time, the value there, and the shape of the way to it.
export type Num = number | string | [at: When, to: number, ease?: Ease][];

// A run of colours, or with `at` one of them, picked by a number from 0 to 1.
export type Fill = string | { tones: string[]; turn?: number; at?: Num };

export type PartKind =
  | "group"
  | "box"
  | "oval"
  | "line"
  | "path"
  | "link"
  | "words"
  | "icon"
  | "picture"
  | "chart"
  | "stage"
  | "solid"
  | "paper";

export interface Move {
  how: string;
  at?: When;
  secs?: number;
  ease?: Ease;
  far?: number;
  each?: number;
}

export interface Row {
  name?: string;
  value: number;
  more?: number[];
  tone?: string;
  icon?: string;
  note?: string;
}

// What a thing with depth is made of.
export type Stuff = "matte" | "clay" | "glossy" | "metal" | "glass" | "glow" | "screen";

// Where a stage is looked at from: `turn` goes around it, `tip` over it. `on` is the id of what is looked at.
interface Seen {
  turn?: Num;
  tip?: Num;
  roll?: Num;
  zoom?: Num;
  near?: Num;
  x?: Num;
  y?: Num;
  z?: Num;
  on?: string;
}

// One place that the eye goes to: it sets off at second `at` and is there `secs` later.
export interface Look extends Seen {
  at: number;
  secs: number;
  ease?: Ease;
  size?: Num;
}

export interface Eye extends Seen {
  focus?: Num;
  sharp?: string;
  far?: Num;
  views?: Look[];
  drift?: Num;
}

// Words in *stars* and the felt pen that runs over them.
export interface Star {
  font?: string;
  weight?: number;
  stretch?: number;
  size?: number;
  fill?: Fill;
  mark?: string;
  at?: When;
  secs?: number;
}

export interface Part {
  id?: string;
  kind: PartKind;
  x?: Num;
  y?: Num;
  w?: Num;
  h?: Num;
  turn?: Num;
  scale?: Num;
  alpha?: Num;
  fill?: Fill;
  line?: string;
  thick?: Num;
  round?: Num;
  shade?: number;
  glow?: number;
  text?: string;
  size?: Num;
  font?: string;
  // In these three a formula may use `u`, the place of a letter in its text from 0 to 1.
  weight?: Num;
  side?: "left" | "middle" | "right";
  // How wide and how leaned the rounded letters are cut, the room between letters and lines, and the caret.
  stretch?: Num;
  slant?: Num;
  space?: Num;
  leap?: number;
  // Where the lines stand in their height, and whether all figures are as wide as each other.
  level?: "top" | "middle" | "bottom";
  even?: boolean;
  caret?: Num;
  star?: Star;
  icon?: string;
  asset?: string;
  play?: Num;
  chart?: { kind: string; data?: string; focus?: string[] } & Record<string, unknown>;
  // The table its formulas read, and copies: with `units` one for every so many of a row's value.
  data?: string;
  many?: { n?: number; data?: string; units?: number } & Record<string, unknown>;
  curve?: string[];
  come?: Move;
  go?: Move;
  clip?: boolean;
  parts?: Part[];
  // Leaned back, and swung like a door.
  tip?: Num;
  flip?: Num;
  // From here on only what counts in a stage. `deep` is how thick a part is, and `act` the movement of a model.
  z?: Num;
  deep?: Num;
  stuff?: Stuff;
  shape?: string;
  eye?: Eye;
  lamp?: Record<string, Num>;
  floor?: { y?: Num; alpha?: Num };
  act?: string;
  joints?: Record<string, Record<string, Num>>;
  cut?: { x?: Num; y?: Num; z?: Num; turn?: Num; tip?: Num; fill?: string };
  shell?: Num;
  apart?: { much?: Num; gap?: Num; axis?: "x" | "y" | "z" };
  stream?: { secs?: Num; loose?: Num; wide?: Num };
  curl?: Num;
  shutter?: Num;
  // A flat part that holds on to a spot in a stage.
  pin?: { to: string; x?: Num; y?: Num; z?: Num; line?: string; thick?: Num; plate?: string };
}

export interface Behind {
  tone?: string | null;
  much?: number;
  dark?: number;
  soft?: number;
  back?: number;
}

export interface Art {
  say: string;
  like?: string;
  style?: string;
  size: [number, number];
  fit?: "inside" | "cover" | "page";
  hold?: "picture" | "window";
  font?: string;
  tones?: Record<string, string>;
  data?: Record<string, Row[]>;
  // Numbers with a name that every formula knows.
  beats?: Record<string, Num>;
  parts: Part[];
  behind?: Behind;
  come?: Move;
  go?: Move;
}

type Loose<T> = { [K in keyof T]?: T[K] | null };

// What is different about a part. `in` names the group that a new one is put into.
export type PartChange = Loose<Omit<Part, "chart">> & {
  chart?: Partial<NonNullable<Part["chart"]>> | null;
  in?: string;
};

// What is different about a graphic. `like` begins again from a ready-made one or from an asset. In `parts` an
// object changes parts by their id, and `null` takes one away.
export type ArtChange = Loose<Omit<Art, "parts" | "behind" | "data" | "tones" | "beats">> & {
  behind?: Loose<Behind> | null;
  data?: Record<string, (Row | [string, ...number[]] | string)[] | null>;
  tones?: Record<string, string | null>;
  beats?: Record<string, Num | null>;
  parts?: Part[] | Record<string, PartChange | null>;
  svg?: string;
};
