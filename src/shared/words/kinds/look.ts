import type { Hex } from "../tone";
import type { Case, Formula, Hold, Kind, Over, Path, Plate, Side, When } from "./names";

export interface Face {
  font: string;
  weight: number;
  width: number;
  slant: number;
  round: number;
  size: number;
  space: number;
  leap: number;
  case: Case;
  side: Side;
  fill: boolean;
  block: boolean;
  steady: boolean;
}

export interface Finish {
  look: Kind;
  much: number;
  when: When;
}

export interface Stuff {
  look: string;
  tone: Formula;
  red: Formula;
  green: Formula;
  blue: Formula;
  light: Formula;
  high: Formula;
  cover: Formula;
  over: Over;
  scale: number;
  speed: number;
  bevel: number;
  gloss: number;
  metal: number;
}

export interface Ink {
  tones: Hex[];
  angle: number;
  over: Over;
  flow: number;
  rim: number;
  rim_tone: Hex | null;
  hollow: boolean;
  shadow: number;
  glow: number;
  glow_tone: Hex | null;
  deep: number;
  deep_tone: Hex | null;
  shine: number;
  finish: Finish[];
  stuff: Stuff;
}

export interface Accent {
  tones: Hex[];
  font: string | null;
  weight: number | null;
  width: number | null;
  slant: number | null;
  hollow: boolean | null;
  size: number;
  stuff: Stuff | null;
}

export interface Back {
  kind: Plate;
  tone: Hex;
  alpha: number;
  round: number;
  pad: number;
}

export interface Spot {
  at: [number, number];
  wide: number;
  turn: number;
  lean: [number, number];
  path: Path;
  bend: number;
  hold: Hold;
}

// `tone` is a flat ground of that colour over the whole picture.
export interface Behind {
  dark: number;
  soft: number;
  back: number;
  tone: Hex | null;
}
