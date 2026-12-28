import type { Block, BlockKind } from "../model/blocks";

export interface Tone {
  top: string;
  low: string;
  ink: string;
  glow: string;
}

export interface Tones {
  block: Record<Exclude<BlockKind, "clip" | "trim"> | "graphic", Tone>;
  zoomBase: string;
  bed: string;
  bedNew: string;
  lifted: string;
  shade: string;
  hover: string;
  edge: string;
  patch: {
    cut: string;
    cutHatch: string;
    cutInk: string;
    speed: string;
    speedHatch: string;
    speedInk: string;
  };
  wave: { back: string; dim: [string, string]; lit: [string, string] };
  ruler: { ink: string; big: string; small: string };
  marquee: { fill: string; line: string };
  ghost: { fill: string; line: string; ink: string };
  sweep: [string, string, string];
  sweepBlend: GlobalCompositeOperation;
  point: string;
  head: string;
  headGlow: string;
  guide: string;
}

const SHARED = {
  head: "#ff5145",
  headGlow: "255 77 64",
  patch: {
    cut: "rgb(15 16 21 / .86)",
    cutHatch: "rgb(255 255 255 / .13)",
    cutInk: "#d5d8e0",
    speed: "rgb(20 90 82 / .72)",
    speedHatch: "rgb(120 255 228 / .3)",
    speedInk: "#c9fff4",
  },
};
const ZOOM: Tone = { top: "#7396ff", low: "#3b62e2", ink: "#ffffff", glow: "80 124 255" };

export const DARK: Tones = {
  ...SHARED,
  block: {
    zoom: ZOOM,
    caption: { top: "#ffc46a40", low: "#ff9f2e2e", ink: "#ffe0ac", glow: "255 178 72" },
    fx: { top: "#ff86ad55", low: "#ee447842", ink: "#ffd0de", glow: "255 96 146" },
    look: { top: "#ff86ad55", low: "#ee447842", ink: "#ffd0de", glow: "255 96 146" },
    text: { top: "#ff86ad55", low: "#ee447842", ink: "#ffd0de", glow: "255 96 146" },
    graphic: { top: "#6fe3ce58", low: "#23a99044", ink: "#c6f8ee", glow: "70 220 196" },
    sound: { top: "#6fdcee50", low: "#22a5cc40", ink: "#d3f8ff", glow: "79 214 232" },
    voice: { top: "#6fdcee50", low: "#22a5cc40", ink: "#d3f8ff", glow: "79 214 232" },
    music: { top: "#6fdcee50", low: "#22a5cc40", ink: "#d3f8ff", glow: "79 214 232" },
    cut: { top: "#8a8f9c", low: "#5b606d", ink: "#f3f3f6", glow: "200 206 220" },
    speed: { top: "#59dcc4", low: "#2aa893", ink: "#d5fff6", glow: "70 220 196" },
    layout: { top: "#6fe6b155", low: "#25b37842", ink: "#c5f7de", glow: "60 210 146" },
    cam: { top: "#a5f5cf", low: "#3ec98d", ink: "#c5f7de", glow: "60 210 146" },
  },
  zoomBase: "#25386f",
  bed: "rgb(255 255 255 / .045)",
  bedNew: "rgb(255 255 255 / .022)",
  lifted: "#23252c",
  shade: "0 0 0",
  hover: "255 255 255",
  edge: "#ffffff",
  wave: { back: "rgb(79 214 232 / .07)", dim: ["#4d8f9e", "#33616d"], lit: ["#b4f4fd", "#3fbfd8"] },
  ruler: { ink: "#a2a5af", big: "#55555c", small: "#333338" },
  marquee: { fill: "rgb(255 255 255 / .07)", line: "rgb(255 255 255 / .4)" },
  ghost: { fill: "rgb(80 124 255 / .24)", line: "#5a80f2", ink: "#dbe4ff" },
  sweep: ["rgb(120 156 255 / 0)", "rgb(150 180 255 / .26)", "rgb(255 255 255 / 0)"],
  sweepBlend: "lighter",
  point: "#8f8f95",
  guide: "#f4c542",
};

export const LIGHT: Tones = {
  ...SHARED,
  block: {
    zoom: ZOOM,
    caption: { top: "#ffd18a", low: "#ffbd5c", ink: "#4d2c00", glow: "214 134 20" },
    fx: { top: "#ffc3d5", low: "#ffa5c0", ink: "#5f0d2b", glow: "214 52 104" },
    look: { top: "#ffc3d5", low: "#ffa5c0", ink: "#5f0d2b", glow: "214 52 104" },
    text: { top: "#ffc3d5", low: "#ffa5c0", ink: "#5f0d2b", glow: "214 52 104" },
    graphic: { top: "#aeeee2", low: "#7fdccb", ink: "#043f37", glow: "18 140 120" },
    sound: { top: "#bdeef7", low: "#93dbea", ink: "#063a47", glow: "13 112 134" },
    voice: { top: "#bdeef7", low: "#93dbea", ink: "#063a47", glow: "13 112 134" },
    music: { top: "#bdeef7", low: "#93dbea", ink: "#063a47", glow: "13 112 134" },
    cut: { top: "#8a8f9c", low: "#5b606d", ink: "#ffffff", glow: "96 104 124" },
    speed: { top: "#59dcc4", low: "#2aa893", ink: "#003c33", glow: "18 140 120" },
    layout: { top: "#b0f0d1", low: "#86dfb5", ink: "#05402a", glow: "22 144 92" },
    cam: { top: "#45c791", low: "#1c9963", ink: "#05402a", glow: "22 144 92" },
  },
  zoomBase: "#c3cffa",
  bed: "rgb(16 24 56 / .06)",
  bedNew: "rgb(16 24 56 / .03)",
  lifted: "#ffffff",
  shade: "24 32 64",
  hover: "255 255 255",
  edge: "#10142a",
  wave: { back: "rgb(10 120 142 / .08)", dim: ["#7fb3bf", "#9cc7d0"], lit: ["#0d7086", "#2a9ab3"] },
  ruler: { ink: "#545b70", big: "#9aa0b3", small: "#c6cad8" },
  marquee: { fill: "rgb(40 70 200 / .1)", line: "rgb(40 70 200 / .6)" },
  ghost: { fill: "rgb(80 124 255 / .2)", line: "#4a6fe6", ink: "#2a4bc4" },
  sweep: ["rgb(70 108 240 / 0)", "rgb(70 108 240 / .22)", "rgb(70 108 240 / 0)"],
  sweepBlend: "source-over",
  point: "#767c90",
  guide: "#d99700",
};

type Coloured = Exclude<BlockKind, "clip" | "trim">;

// Graphics lie among the effects and have a colour of their own.
export const toneFor = (tones: Tones, kind: Coloured, mark?: Block["mark"]): Tone =>
  tones.block[mark === "graphics" ? "graphic" : kind];
