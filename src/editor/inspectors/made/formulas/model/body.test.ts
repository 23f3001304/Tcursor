import { describe, expect, it } from "vitest";
import type { Knob } from "../../../../../shared/made/types";
import {
  asChoice,
  addKnob,
  formulaOf,
  inLines,
  inOneLine,
  keyError,
  renameKnob,
  withFormula,
  withoutKnob,
  withoutPart,
  wrongOf,
  type Body,
} from "./body";
import { keysOf } from "./keys";

const knob = (key: string): Knob => ({ key, name: key, from: 0, to: 1, at: 0.5 });
const body: Body = {
  parts: [
    { pixels: { with: "a = far * 2; b = a", gain: "a + far - farther", beyond: "stretch" } },
    { sheets: { of: "window", z: "far" } },
  ],
  knobs: [knob("far")],
};

describe("changing the formulas", () => {
  it("writes one, and leaves everything else alone", () => {
    const next = withFormula(body, 1, "z", "0.5");
    expect(next.parts[1]).toEqual({ sheets: { of: "window", z: "0.5" } });
    expect(next.parts[0]).toBe(body.parts[0]);
    expect(formulaOf(withFormula(body, 1, "z", undefined).parts[1], "z")).toBeUndefined();
    expect(withoutPart(body, 0).parts).toEqual([body.parts[1]]);
  });

  it("shows the own steps one below the other, and keeps them in one line", () => {
    expect(inLines("a = 1; b = 2;")).toBe("a = 1;\nb = 2;");
    expect(inOneLine("a = 1;\n  b = 2 ")).toBe("a = 1; b = 2");
  });

  it("offers the next clip only where there is one", () => {
    const has = (cut: boolean) => keysOf(body.parts[0], cut).some((k) => k.key === "next");
    expect([has(true), has(false)]).toEqual([true, false]);
    expect(keysOf(body.parts[1], false).some((k) => k.key === "turn_y")).toBe(true);
  });
});

describe("the sliders", () => {
  it("turn into a choice and back", () => {
    const k: Knob = { key: "a", name: "A", from: 0, to: 9, at: 5 };
    expect(asChoice(k, ["One", "Two", "Three"])).toMatchObject({ from: 0, to: 2, at: 2 });
    expect(asChoice(k, ["One"])).toEqual({ names: [] });
  });

  it("get a short name that is free", () => {
    const two = addKnob(addKnob(body));
    expect(two.knobs.map((k) => k.key)).toEqual(["far", "slider1", "slider2"]);
    expect(addKnob(withoutKnob(two, 1)).knobs.map((k) => k.key)).toEqual(["far", "slider2", "slider1"]);
  });

  it("take the formulas along when the short name changes, but only the whole word", () => {
    const next = renameKnob(body, 0, "deep");
    expect(next.knobs[0].key).toBe("deep");
    expect(next.parts).toEqual([
      { pixels: { with: "a = deep * 2; b = a", gain: "a + deep - farther", beyond: "stretch" } },
      { sheets: { of: "window", z: "deep" } },
    ]);
  });

  it("do not take a name that means something already", () => {
    const why = (key: string) => keyError(key, body, 0);
    expect(["deep", "far", "far2"].map(why)).toEqual(["", "", ""]);
    for (const taken of ["x", "p", "sin", "pi", "a", "lum"]) expect(why(taken)).toContain("already means");
    for (const odd of ["", "2far", "so far", "a".repeat(21)]) expect(why(odd)).toContain("letter first");
  });
});

describe("what the engine says", () => {
  it("goes to the formula it means, not to the one that was typed in", () => {
    const said =
      'The formula "gain" of part 2 makes no sense: "wob" is not known here. There are x, y, pi and tau.';
    expect(wrongOf(said, { part: 0, key: "with" })).toEqual({
      at: { part: 1, key: "gain" },
      why: '"wob" is not known here.',
    });
  });

  it("stays with what was typed when it names no formula", () => {
    const wrong = wrongOf(new Error('A knob has no good key: "x".'), { part: "knob", key: "x" });
    expect(wrong).toMatchObject({
      at: { part: "knob", key: "x" },
      why: expect.stringContaining("no good key"),
    });
  });
});
