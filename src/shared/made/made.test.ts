// @vitest-environment node
import { describe, expect, it } from "vitest";
import { LOOKS } from "../looks/catalog";
import {
  asItIs,
  isMade,
  knobNow,
  lookOf,
  onWords,
  sameMade,
  usesName,
  usesPlace,
  usesStrength,
  usesTones,
  wholeMade,
} from "./made";
import { LOOKING, MADE_FUNCTIONS, PIXEL_NAMES, SHEET_NAMES, WORD_NAMES } from "./names";
import { TEXT_GROUPS } from "../words/recipes";
import { madeOf, madeStill, READY, READY_GROUPS, readyFor, readyOf } from "./recipes";
import type { Made } from "./types";

const NODE_FS = "node:fs";
const { readFileSync } = (await import(NODE_FS)) as { readFileSync(p: string, enc: "utf8"): string };
const rust = (path: string) => readFileSync(`src-tauri/src/${path}`, "utf8");
const list = (text: string, name: string) =>
  [
    ...text
      .split(`const ${name}:`)[1]
      .split("= [")[1]
      .split("];")[0]
      .matchAll(/"(\w+)"/g),
  ].map((m) => m[1]);

const dive = madeOf(readyOf("dive")!);
const glow: Made = { name: "Glow", on: "window", come: 0.4, go: 0.2, ease: "out", parts: [{ pixels: {} }] };
const withGain = (gain: string): Made => ({ ...glow, parts: [{ pixels: { gain } }] });

describe("the ready-made effects", () => {
  it("each have a name, a length and a group that exists", () => {
    const groups = READY_GROUPS.map((g) => g.key);
    expect(new Set(READY.map((r) => r.key)).size).toBe(READY.length);
    expect(READY.filter((r) => !r.name || !r.say.endsWith(".") || !(r.secs > 0))).toEqual([]);
    expect(groups.filter((g) => !READY.some((r) => r.group === g))).toEqual([]);
    expect(READY.every((r) => groups.includes(r.group))).toBe(true);
    expect(madeStill("dive")).toBe("made/dive");
  });

  it("lie on places the catalogue knows", () => {
    const all = LOOKS.filter((e) => e.group === "own").map((e) => e.key);
    expect(all.every(isMade)).toBe(true);
    expect(READY.every((r) => all.includes(lookOf(madeOf(r).on)))).toBe(true);
    expect([isMade("tilt"), isMade("free-text"), isMade("made-up")]).toEqual([false, false, false]);
  });

  it("bring words exactly when they work on words", () => {
    expect(READY.filter((r) => onWords(madeOf(r)) !== !!r.words).map((r) => r.key)).toEqual([]);
  });

  it("are offered in place of one of their own kind", () => {
    const groups = (look: string) => new Set(readyFor({ look }).map((r) => r.group));
    const onText = ["type", ...TEXT_GROUPS.map((g) => g.key)];
    expect(onText).toEqual(expect.arrayContaining([...groups("free-text")]));
    expect([...groups("made-cut")]).toEqual([
      "changes",
      "grids",
      "blocks",
      "letters",
      "dither",
      "signal",
      "flash",
    ]);
    expect(groups("made-space").has("changes")).toBe(false);
    expect(groups("made-space").has("type")).toBe(false);
  });
});

describe("one effect", () => {
  it("has the value of a slider that was set, in its bounds, or the one it begins with", () => {
    const [far] = dive.knobs!;
    expect(knobNow(far, undefined)).toBe(1.8);
    expect(knobNow(far, { far: 3 })).toBe(3);
    expect(knobNow(far, { far: 90 })).toBe(4);
    expect(asItIs(dive, { far: 3 }).knobs[0].at).toBe(3);
  });

  it("says what its formulas need", () => {
    expect([usesStrength(withGain("1 + s * 2")), usesStrength(withGain("smoothstep(0, 1, s2)"))]).toEqual([
      true,
      false,
    ]);
    expect(usesPlace(madeOf(readyOf("one-colour-left")!))).toBe(true);
    expect([usesPlace(dive), usesName(dive, "k"), usesName(dive, "p")]).toEqual([false, true, false]);
    expect([usesTones(dive), usesTones(withGain("1"))]).toEqual([false, false]);
    expect(usesTones({ ...glow, parts: [{ pixels: { glow: "p" } }] })).toBe(true);
  });

  it("is the same with and without what is as usual", () => {
    const { knobs, ...bare } = dive;
    expect(sameMade(dive, { ...bare, knobs, tones: undefined, fps: 0 })).toBe(true);
    expect(sameMade(glow, { ...glow, parts: [{ pixels: { x: "", beyond: "stretch" } }] })).toBe(true);
    expect(sameMade(glow, withGain("2"))).toBe(false);
    expect(sameMade(glow, { ...glow, parts: [{ sheets: {} }] })).toBe(false);
    expect(wholeMade({ name: "A", tones: null })).toMatchObject({ name: "A", tones: [], fps: 0 });
  });
});

describe("the help for formulas", () => {
  const said = (all: typeof PIXEL_NAMES) => all.flatMap((g) => g.names.map(([name]) => name));
  const called = (all: readonly string[]) => all.filter((f) => f.includes("(")).map((f) => f.split("(")[0]);

  it("names everything the engine knows, and nothing else", () => {
    const names = rust("edit/made/names.rs");
    const has = (...sets: string[]) => new Set(sets.flatMap((s) => list(names, s)));
    expect(new Set(said(PIXEL_NAMES))).toEqual(has("EVERY", "FLASH", "POINT", "SEEN"));
    expect(new Set(said(SHEET_NAMES))).toEqual(has("EVERY", "FLASH", "CORNER", "ON_SHEET", "SEEN"));
    expect(new Set(said([WORD_NAMES]))).toEqual(has("WORD"));
  });

  it("lists every function, with one name for those that have two", () => {
    const fun = rust("export/looks/core/formula/fun.rs");
    const twice = ["atan2", "lerp"];
    expect(new Set([...called(MADE_FUNCTIONS), ...twice])).toEqual(new Set(list(fun, "FUNS")));
    expect(new Set(called(LOOKING))).toEqual(new Set(list(fun, "PICTURE")));
  });
});
