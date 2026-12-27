import { describe, expect, it } from "vitest";
import { look } from "../../shared/looks/look.fixture";
import type { Words } from "../../shared/words/types";
import { firstWords, isFree, spoken, textRamps } from "./freeText";

const text = (words: Words, len = 4000) => look("t", "free-text", 1000, 1000 + len, { words });

describe("what a free text is called", () => {
  it("is its first line, without the signs around the words", () => {
    expect(firstWords({ text: "\n  Say *it* loud\nand again" })).toBe("Say it loud");
    expect(spoken("Used by {0>12,000} *people*")).toBe("Used by 12,000 people");
    expect([firstWords({ text: " * " }), firstWords(undefined)]).toEqual(["", ""]);
  });
  it("is known by its key", () => {
    expect([isFree(text({ text: "a" })), isFree(look("t", "tilt", 0, 9)), isFree(null)]).toEqual([
      true,
      false,
      false,
    ]);
  });
});

describe("how long it comes in and leaves", () => {
  const steps = [
    { secs: 0.7, spread: 0.3 },
    { at: 2, secs: 0.4, spread: 0 },
    { end: true, secs: 0.5, spread: 0.1 },
  ];
  it("lasts until the last step of each end is done", () => {
    expect(textRamps(text({ text: "a", steps }))).toEqual([2400, 600]);
    expect(textRamps(text({ text: "a" }))).toEqual([0, 0]);
  });
  it("is quicker in a block that is too short", () => {
    expect(textRamps(text({ text: "a", steps }, 1500))).toEqual([1200, 300]);
  });
});
