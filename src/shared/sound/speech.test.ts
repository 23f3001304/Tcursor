import { expect, it } from "vitest";
import { said } from "./sound.fixture";
import { heardText, longMs, paragraphs, sayOf } from "./speech";

it("shows only the words that are heard when an end was pulled in", () => {
  const all = said("one two three four");
  expect([heardText(all), longMs(all)]).toEqual(["one two three four", 2000]);
  const some = { ...all, part: [450, 1500] as [number, number] };
  expect([heardText(some), longMs(some)]).toEqual(["two three", 1050]);
});

it("makes a piece of each paragraph, and none of an empty one", () => {
  expect(paragraphs("  One. Two.\n\n\nThree?\n ... \n")).toEqual(["One. Two.", "Three?"]);
  expect(paragraphs("\u00dcbung\r\n42")).toEqual(["\u00dcbung", "42"]);
});

it("asks for the same thing again", () => {
  expect(sayOf(said("one", { pace: 0.9 }))).toEqual({ say: "one", voice: "Ada", pace: 0.9 });
});
