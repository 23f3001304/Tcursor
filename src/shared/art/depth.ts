import type { Ease, Num } from "./types";

// What a thing with depth is made of.
export type Stuff =
  | "matte"
  | "clay"
  | "glossy"
  | "metal"
  | "glass"
  | "glow"
  | "screen"
  | "paper"
  | "rubber"
  | "satin"
  | "lacquer"
  | "stone"
  | "brushed";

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
