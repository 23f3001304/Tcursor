import { expect, it } from "vitest";
import { LOOK_THINGS } from "../model/lookThings";
import { THINGS } from "../model/things";
import { findThings } from "./findThings";

const names = (query: string) => findThings([...THINGS, ...LOOK_THINGS], query).map((t) => t.name);

it("shows names that start with the words first, then other names, then what it does", () => {
  const found = names("word");
  expect(found[0]).toBe("Word by word");
  expect(found.indexOf("Pop word")).toBeLessThan(found.indexOf("Text"));
});

it("needs every word, and only looks for whole beginnings outside the name", () => {
  expect(names("glass rain")).toEqual(["Rain on glass"]);
  expect(names("word")).not.toContain("Blur");
  expect(names("qqq")).toEqual([]);
});

it("keeps everything, in its own order, without words", () => {
  expect(names("  ").slice(0, 2)).toEqual(["Zoom", "Text"]);
  expect(names("")).toHaveLength(THINGS.length + LOOK_THINGS.length);
});
