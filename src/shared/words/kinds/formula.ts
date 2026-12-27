export type Said = readonly [name: string, is: string];

const COME: Said = ["p", "how much of the text is in, 0 to 1"];
const LEFT: Said = ["left", "seconds until it ends"];
const LEN: Said = ["len", "how long it lasts"];
const TIME: Said = ["t", "seconds since it began"];
const ACROSS: Said = ["x", "across, in letter heights"];
const DOWN: Said = ["y", "down, in letter heights"];

export const OF_STUFF: readonly Said[] = [
  ACROSS,
  DOWN,
  ["u", "across the text, 0 to 1"],
  ["v", "down the text, 0 to 1"],
  ["e", "how deep inside the letter"],
  TIME,
  ["i", "which letter it is"],
  ["r", "a chance number per letter"],
  COME,
];

export const OF_WARP: readonly Said[] = [
  ACROSS,
  DOWN,
  ["u", "across the picture, 0 to 1"],
  ["v", "down the picture, 0 to 1"],
  TIME,
  LEFT,
  LEN,
  COME,
];

export const OF_AIR: readonly Said[] = [
  ...OF_WARP,
  ["on", "1 on a letter, else 0"],
  ["near", "1 at the letters, 0 far away"],
];

export const OF_PLAY: readonly Said[] = [
  TIME,
  LEFT,
  LEN,
  ["i", "which one it is, from 0"],
  ["n", "how many there are"],
  ["k", "0 for the first, 1 for the last"],
  ["r", "a chance number of its own"],
  ["x", "where it rests, across"],
  ["y", "where it rests, down"],
  ["word", "which word it is in"],
  ["line", "which line it is on"],
  ["mx", "from it to the mouse, across"],
  ["my", "from it to the mouse, down"],
  ["click", "seconds since the last click"],
  ["cx", "from it to that click, across"],
  ["cy", "from it to that click, down"],
];

export const FUNCTIONS: readonly string[] = [
  "sin(a)",
  "cos(a)",
  "tan(a)",
  "atan(y, x)",
  "abs(a)",
  "sign(a)",
  "floor(a)",
  "ceil(a)",
  "round(a)",
  "fract(a)",
  "sqrt(a)",
  "exp(a)",
  "log(a)",
  "pow(a, b)",
  "mod(a, b)",
  "min(a, b)",
  "max(a, b)",
  "clamp(a, from, to)",
  "mix(a, b, much)",
  "step(edge, a)",
  "smoothstep(from, to, a)",
  "length(x, y)",
  "if(is, then, else)",
  "rand(a)",
  "noise(x, y)",
  "fbm(x, y)",
  "ease(a)",
  "spring(a)",
  "bounce(a)",
  "pulse(a, at, wide)",
  "pi",
  "tau",
];
