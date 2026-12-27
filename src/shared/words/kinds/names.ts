export type Case = "typed" | "upper" | "lower";
export type Side = "left" | "middle" | "right";
export type Over = "all" | "line" | "word" | "letter";
export type Plate = "none" | "all" | "line" | "word" | "accent" | "under" | "side";
export type Path = "straight" | "arc" | "circle" | "wave";
export type Hold = "picture" | "window";
export type Show = "together" | "word" | "line";
export type By = "letter" | "word" | "line" | "all";
export type Order = "first" | "last" | "middle" | "edges" | "chance";
export type Ease = "smooth" | "even" | "in" | "out" | "snap" | "over" | "spring" | "bounce" | "ticks";
// Words can be named by their number, from 0, or by what they say.
export type Who = "all" | "accent" | "rest" | "odd" | "even" | number[] | string[];
export type Around = "middle" | "top" | "bottom" | "left" | "right";
export type WaveShape = "sway" | "beat" | "hop" | "shake" | "drift" | "round";
export type When = "always" | "coming" | "leaving" | "ends" | "bursts" | "turns";
export type Kind =
  | "glow"
  | "liquid"
  | "glitch"
  | "split"
  | "ripple"
  | "rays"
  | "glass"
  | "dots"
  | "pixels"
  | "lines"
  | "long"
  | "picture";
export type What =
  | "x"
  | "y"
  | "z"
  | "turn"
  | "flip"
  | "spin"
  | "size"
  | "wide"
  | "tall"
  | "slant"
  | "alpha"
  | "blur"
  | "bold"
  | "weight"
  | "width"
  | "apart"
  | "room";
export type Shape =
  "box" | "ring" | "line" | "corners" | "cross" | "tick" | "arrow" | "wave" | "scribble" | "hand";

// A sum in the engine's own small language, worked out again for every point or letter. Empty: not used.
export type Formula = string;
