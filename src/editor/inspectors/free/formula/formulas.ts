import {
  OF_AIR,
  OF_MARK,
  OF_PLAY,
  OF_STUFF,
  OF_WARP,
  type Said,
} from "../../../../shared/words/kinds/formula";
import type {
  Air,
  Mark,
  MarkPart,
  Play,
  PlayPart,
  Stuff,
  WholeWords,
  WordsChange,
} from "../../../../shared/words/types";
import { MARK, PLAY } from "../../../../shared/words/words";

// One place in a text that takes a formula of the person's own.
export interface Slot {
  key: string;
  label: string;
  says: string;
  names: readonly Said[];
  now: (w: WholeWords) => string;
  put: (w: WholeWords, formula: string) => WordsChange;
}

type StuffPart = "tone" | "red" | "green" | "blue" | "light" | "high" | "cover";

const stuff = (part: StuffPart, label: string, says: string): Slot => ({
  key: part,
  label,
  says,
  names: OF_STUFF,
  now: (w) => w.ink.stuff[part],
  put: (_, formula) => ({ ink: { stuff: { [part]: formula || null } as Partial<Stuff> } }),
});
const air = (part: "tone" | "much", label: string, says: string): Slot => ({
  key: `air-${part}`,
  label,
  says,
  names: OF_AIR,
  now: (w) => w.air[part],
  put: (_, formula) => ({ air: { [part]: formula || null } as Partial<Air> }),
});
const warp = (part: "x" | "y", label: string, says: string): Slot => ({
  key: `warp-${part}`,
  label,
  says,
  names: OF_WARP,
  now: (w) => w.warp[part],
  put: (_, formula) => ({ warp: { [part]: formula || null } }),
});
export const playSlot = (at: number, part: PlayPart, label: string, says: string): Slot => ({
  key: `play-${part}`,
  label,
  says,
  names: OF_PLAY,
  now: (w) => w.play[at]?.[part] ?? "",
  put: (w, formula) => {
    const all: Play[] = w.play.length ? w.play : [PLAY];
    return { play: all.map((p, i) => (i === at ? { ...p, [part]: formula } : p)) };
  },
});

export const WARP_SLOTS: readonly Slot[] = [
  warp("x", "Push across", "How far each point moves to the right, in letter heights."),
  warp("y", "Push down", "How far each point moves down, in letter heights."),
];

export const LOOK_SLOTS: readonly Slot[] = [
  stuff("tone", "Colour", "Where in its own colours a point lies: 0 is the first, 1 the last."),
  stuff("high", "Height", "How far a point stands out, for the light to fall on."),
  stuff("light", "Light", "Brighter above 0, darker below."),
  stuff("cover", "Holes", "1 is there, 0 is a hole."),
  stuff("red", "Red", "The colour itself, 0 to 1. Takes the place of its own colours."),
  stuff("green", "Green", "The colour itself, 0 to 1. Takes the place of its own colours."),
  stuff("blue", "Blue", "The colour itself, 0 to 1. Takes the place of its own colours."),
  air("much", "Air around it", "How much is drawn there over the whole picture, 0 to 1."),
  air("tone", "Colour of the air", "Where in the colours of the air a point lies, 0 to 1."),
];

const PLAY_PARTS: readonly [PlayPart, string, string][] = [
  ["y", "Down", "In letter heights."],
  ["x", "Across", "In letter heights."],
  ["z", "Nearer", "In letter heights, towards you."],
  ["turn", "Turned", "In degrees, like a wheel."],
  ["flip", "Flipped over", "In degrees, over its top."],
  ["spin", "Spun round", "In degrees, around its side."],
  ["slant", "Slanted", "In degrees."],
  ["size", "Size", "1 is as it is."],
  ["wide", "Stretched wide", "1 is as it is."],
  ["tall", "Stretched tall", "1 is as it is."],
  ["alpha", "Visible", "1 is there, 0 is gone."],
  ["blur", "Blurred", "0 is sharp."],
  ["bold", "Thicker", "0 is as it is, 1 is the thickest."],
  ["weight", "Letter weight", "Added to the weight of the letters: 300 is much heavier."],
  ["width", "Letter width", "Added to the width of the letters, in percent."],
  ["apart", "Apart", "In letter heights for every letter."],
  ["dust", "Dust", "0 is whole, 1 is gone in grains."],
  ["wrong", "Wrong letters", "0 is right, 1 is wrong."],
  ["room", "Room it takes", "1 is its own place, 0 closes the line up around it."],
];
export const playSlots = (at: number): Slot[] =>
  PLAY_PARTS.map(([part, label, says]) => playSlot(at, part, label, says));

const MARK_PARTS: readonly [MarkPart, string, string][] = [
  ["x", "Across", "From the middle of its part, in letter heights."],
  ["y", "Down", "From the middle of its part, in letter heights."],
  ["wide", "Width", "In letter heights. Empty: as wide as its part."],
  ["high", "Height", "In letter heights. Empty: as high as its part."],
  ["turn", "Turned", "In degrees, like a wheel."],
  ["round", "Round corners", "In letter heights."],
  ["rim", "Line", "How thick its line is, in letter heights. A box or a ring without one is filled."],
  ["part", "How much is drawn", "0 is nothing yet, 1 the whole line."],
  ["alpha", "Visible", "1 is there, 0 is gone. Empty: as much as its letters."],
  ["tone", "Colour", "Where in its colours it lies: 0 is the first, 1 the last."],
];
const markSlot = (at: number, part: MarkPart, label: string, says: string): Slot => ({
  key: `mark-${part}`,
  label,
  says,
  names: OF_MARK,
  now: (w) => w.marks[at]?.[part] ?? "",
  put: (w, formula) => {
    const all: Mark[] = w.marks.length ? w.marks : [MARK];
    return { marks: all.map((m, i) => (i === at ? { ...m, [part]: formula } : m)) };
  },
});
export const markSlots = (at: number): Slot[] =>
  MARK_PARTS.map(([part, label, says]) => markSlot(at, part, label, says));

const REASON = /makes no sense:\s*/;

// The engine names the field first, which the person is looking at already.
export function whyNot(error: unknown): string {
  const text = String(error instanceof Error ? error.message : error).replace(/^Error:\s*/, "");
  const at = REASON.exec(text);
  const why = at ? text.slice(at.index + at[0].length) : text;
  return why.charAt(0).toUpperCase() + why.slice(1) + (/[.!?]$/.test(why) ? "" : ".");
}
