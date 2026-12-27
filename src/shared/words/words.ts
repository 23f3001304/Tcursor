import type { Finish, Play, Pose, Step, Stuff, Wave, WholeWords, Words } from "./types";

export const FREE_TEXT = "free-text";
export const MAX_CHARS = 300;
export const MAX_STEPS = 12;
export const MAX_WAVES = 6;
export const MAX_FINISHES = 4;
export const MAX_PLAYS = 4;
export const MAX_ECHOES = 8;
export const MAX_TONES = 4;
export const MAX_FORMULA = 600;

export const REST: Pose = {
  x: 0,
  y: 0,
  z: 0,
  turn: 0,
  flip: 0,
  spin: 0,
  size: 1,
  wide: 1,
  tall: 1,
  slant: 0,
  alpha: 1,
  blur: 0,
  bold: 0,
  weight: 0,
  width: 0,
  apart: 0,
  dust: 0,
  wrong: 0,
  tone: null,
  chance: 0,
  slot: false,
};

export const STEP: Step = {
  at: 0,
  end: false,
  secs: 0.6,
  spread: 0.3,
  to: {},
  by: "letter",
  order: "first",
  ease: "smooth",
  who: "all",
  around: "middle",
};

export const WAVE: Wave = {
  what: "y",
  much: 0.12,
  secs: 2,
  lag: 0.08,
  shape: "sway",
  by: "letter",
  who: "all",
  around: "middle",
};

export const FINISH: Finish = { look: "glow", much: 0.5, when: "always" };

export const PLAY: Play = {
  by: "letter",
  who: "all",
  around: "middle",
  slot: false,
  x: "",
  y: "",
  z: "",
  turn: "",
  flip: "",
  spin: "",
  slant: "",
  apart: "",
  size: "",
  wide: "",
  tall: "",
  alpha: "",
  blur: "",
  bold: "",
  weight: "",
  width: "",
  dust: "",
  wrong: "",
};

export const STUFF: Stuff = {
  look: "",
  tone: "",
  red: "",
  green: "",
  blue: "",
  light: "",
  high: "",
  cover: "",
  over: "all",
  scale: 1,
  speed: 1,
  bevel: 0,
  gloss: 0,
  metal: 0,
};

export const PLAIN: WholeWords = {
  text: "",
  face: {
    font: "rounded",
    weight: 700,
    width: 100,
    slant: 0,
    round: 0,
    size: 0.13,
    space: -0.02,
    leap: 1.1,
    case: "typed",
    side: "middle",
    fill: false,
    block: false,
    steady: false,
  },
  ink: {
    tones: ["#fbfaf7"],
    alpha: 1,
    light: 1,
    angle: 90,
    over: "all",
    flow: 0,
    rim: 0,
    rim_tone: null,
    hollow: false,
    shadow: 0.5,
    glow: 0,
    glow_tone: null,
    deep: 0,
    deep_tone: null,
    shine: 0,
    finish: [],
    stuff: STUFF,
  },
  accent: {
    tones: [],
    font: null,
    weight: null,
    width: null,
    slant: null,
    hollow: null,
    size: 1,
    stuff: null,
  },
  back: { kind: "none", tone: "#0e1a2f", alpha: 0.9, round: 0.3, pad: 0.3 },
  spot: { at: [0.5, 0.5], wide: 0.86, turn: 0, lean: [0, 0], path: "straight", bend: 0.5, hold: "picture" },
  show: "together",
  from: REST,
  steps: [],
  waves: [],
  play: [],
  warp: { x: "", y: "" },
  air: { tones: [], tone: "", much: "", light: false, front: false },
  finish: [],
  trail: 0,
  echo: { many: 0, x: 0, y: 1, z: 0, lag: 0, fade: 0.3, both: true, hollow: true },
  behind: { dark: 0, soft: 0, back: 0, tone: null, much: 1 },
  style: "",
  motion: "",
};

const finishes = (all: Partial<Finish>[] = []): Finish[] => all.map((f) => ({ ...FINISH, ...f }));

export function whole(w: Words | undefined): WholeWords {
  if (!w) return PLAIN;
  return {
    ...PLAIN,
    ...w,
    face: { ...PLAIN.face, ...w.face },
    ink: { ...PLAIN.ink, ...w.ink, finish: finishes(w.ink?.finish), stuff: { ...STUFF, ...w.ink?.stuff } },
    accent: { ...PLAIN.accent, ...w.accent, stuff: w.accent?.stuff ? { ...STUFF, ...w.accent.stuff } : null },
    back: { ...PLAIN.back, ...w.back },
    spot: { ...PLAIN.spot, ...w.spot },
    from: { ...REST, ...w.from },
    steps: (w.steps ?? []).map((s) => ({ ...STEP, ...s })),
    waves: (w.waves ?? []).map((v) => ({ ...WAVE, ...v })),
    play: (w.play ?? []).map((v) => ({ ...PLAY, ...v })),
    warp: { ...PLAIN.warp, ...w.warp },
    air: { ...PLAIN.air, ...w.air },
    finish: finishes(w.finish),
    echo: { ...PLAIN.echo, ...w.echo },
    behind: { ...PLAIN.behind, ...w.behind },
  };
}
