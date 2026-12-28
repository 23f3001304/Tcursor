import type {
  Around,
  By,
  Case,
  Ease,
  Hold,
  Kind,
  Order,
  Over,
  Path,
  Plate,
  Shape,
  Show,
  Side,
  WaveShape,
  What,
  When,
  Who,
} from "../../../../shared/words/types";

export interface Option<T extends string> {
  value: T;
  label: string;
  title?: string;
}
const list = <T extends string>(all: Record<T, string>): Option<T>[] =>
  (Object.keys(all) as T[]).map((value) => ({ value, label: all[value] }));

export const FONTS = list({
  rounded: "Rounded",
  classic: "Classic",
  typewriter: "Typewriter",
  poster: "Poster",
  italic: "Italic",
  hand: "By hand",
});
export const CASES: Option<Case>[] = [
  { value: "typed", label: "Aa", title: "As you typed it" },
  { value: "upper", label: "AA", title: "All large letters" },
  { value: "lower", label: "aa", title: "All small letters" },
];
export const SIDES = list<Side>({ left: "Left", middle: "Middle", right: "Right" });
export const SHOWS: Option<Show>[] = [
  { value: "together", label: "Together", title: "All of it at once" },
  { value: "word", label: "Words", title: "One word after the other, in the same place" },
  { value: "line", label: "Lines", title: "One line after the other, in the same place" },
];
export const PATHS = list<Path>({ straight: "Straight", arc: "Arc", circle: "Circle", wave: "Wave" });
export const HOLDS: Option<Hold>[] = [
  { value: "picture", label: "Picture", title: "Stands still over the picture" },
  { value: "window", label: "Window", title: "Lies on the window and moves with it" },
];
export const OVERS = list<Over>({ all: "Text", line: "Line", word: "Word", letter: "Letter" });
export const PLATES = list<Plate>({
  none: "None",
  all: "Behind all of it",
  line: "Behind each line",
  word: "Behind each word",
  accent: "A marker behind the accent",
  under: "A line under the accent",
  side: "A line beside it",
});
export const KINDS = list<Kind>({
  glow: "Halo",
  liquid: "Liquid",
  glitch: "Glitch",
  split: "Split colours",
  ripple: "Ripple",
  rays: "Rays",
  glass: "Glass",
  dots: "Dots",
  pixels: "Pixels",
  lines: "Lines",
  long: "Long shadow",
  picture: "Window to the picture",
});
export const WHENS = list<When>({
  always: "All the time",
  coming: "While it comes in",
  leaving: "While it leaves",
  ends: "At both ends",
  bursts: "Now and then",
  turns: "While one gives way to the next",
});

export const BYS = list<By>({ letter: "Letter", word: "Word", line: "Line", all: "All" });
export const ORDERS = list<Order>({
  first: "From the first",
  last: "From the last",
  middle: "From the middle",
  edges: "From both ends",
  chance: "In any order",
});
export const EASES = list<Ease>({
  smooth: "Smooth",
  even: "Even",
  in: "Slow start",
  out: "Soft landing",
  snap: "Snap",
  over: "A little too far",
  spring: "Spring",
  bounce: "Bounce",
  ticks: "Clock ticks",
});
export const AROUNDS = list<Around>({
  middle: "Its middle",
  top: "Its top",
  bottom: "Its foot",
  left: "Its left side",
  right: "Its right side",
});
export const SHAPES = list<WaveShape>({
  sway: "Sway",
  beat: "Beat",
  hop: "Hop",
  shake: "Shake",
  drift: "Drift",
  round: "Turn on and on",
});
export const WHATS = list<What>({
  y: "Up and down",
  x: "Side to side",
  z: "Nearer and back",
  turn: "Turn",
  flip: "Flip over",
  spin: "Spin round",
  size: "Size",
  wide: "Stretch across",
  tall: "Stretch up",
  slant: "Slant",
  alpha: "See-through",
  blur: "Blur",
  bold: "Thickness",
  weight: "Letter weight",
  width: "Letter width",
  apart: "Apart",
  room: "Room it takes",
});
export const MARKS = list<Shape>({
  box: "Box",
  ring: "Ring",
  line: "Line",
  corners: "Corners of a frame",
  arrow: "Arrow",
  tick: "Tick",
  cross: "Cross",
  wave: "Wavy line",
  scribble: "Loop by hand",
  hand: "Mouse pointer",
});

type Group = Extract<Who, string>;
const GROUPS = list<Group>({
  all: "All of it",
  accent: "Only the accent",
  rest: "All but the accent",
  odd: "Every second one",
  even: "The ones between",
});
const OWN = "own";

// Words can be named by their number or by what they say too. Such a choice is kept and shown, but only the AI can make it.
export function whoOptions(who: Who): { value: string; options: Option<string>[] } {
  if (typeof who === "string") return { value: who, options: GROUPS };
  const names = who.map((n) => (typeof n === "number" ? n + 1 : `"${n}"`));
  const label = `${who.length === 1 ? "Word" : "Words"} ${names.join(", ")}`;
  return { value: OWN, options: [{ value: OWN, label }, ...GROUPS] };
}
export const whoOf = (value: string, now: Who): Who => (value === OWN ? now : (value as Group));

export const labelIn = <T extends string>(all: readonly Option<T>[], value: T): string =>
  all.find((o) => o.value === value)?.label ?? value;
