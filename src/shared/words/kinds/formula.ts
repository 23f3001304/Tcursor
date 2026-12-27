export type Said = readonly [name: string, is: string];

const COME: Said = ["p", "how much of the text is in, 0 to 1"];
const LEFT: Said = ["left", "seconds until it ends"];
const LEN: Said = ["len", "how long it lasts"];
const TIME: Said = ["t", "seconds since it began"];
const POINTER: readonly Said[] = [
  ["mx", "from it to the mouse, across"],
  ["my", "from it to the mouse, down"],
  ["cx", "from it to the last click, across"],
  ["cy", "from it to the last click, down"],
  ["click", "seconds since the last click"],
];
const AROUND: readonly Said[] = [
  ["aw", "how wide the whole text is"],
  ["ah", "how high the whole text is"],
  ["pic_w", "how wide the picture is"],
  ["pic_h", "how high the picture is"],
  ["win_x", "from the text to the middle of the window, across"],
  ["win_y", "from the text to the middle of the window, down"],
  ["win_w", "how wide the window is"],
  ["win_h", "how high the window is"],
  ["eye", "how far away the viewer is"],
];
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
  ...POINTER,
];

export const OF_AIR: readonly Said[] = [
  ...OF_WARP,
  ["on", "1 on a letter, else 0"],
  ["near", "1 at the letters, 0 far away"],
];

const OF_PART: readonly Said[] = [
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
  ...POINTER,
  ...AROUND,
];

export const OF_PLAY: readonly Said[] = [
  ...OF_PART,
  ["pw", "how wide its part is"],
  ["j", "which letter of its word, or word of its line, from 0"],
  ["jn", "how many of those there are"],
];

export const OF_MARK: readonly Said[] = [
  ...OF_PART,
  ["p", "how much of its letters is there, 0 to 1"],
  ["w", "how wide its part is right now"],
  ["h", "how high its part is right now"],
  ["rows", "how many of its lines have begun"],
  ["tip_x", "where its last letter ends, across"],
  ["tip_y", "where its last letter is, down"],
  ["counted", "how far its number has counted, 0 to 1"],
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
