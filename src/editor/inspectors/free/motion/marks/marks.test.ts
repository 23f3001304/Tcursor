import { expect, it } from "vitest";
import { MARK, whole } from "../../../../../shared/words/words";
import { markSlots } from "../../formula/formulas";
import { MARKS, whoOptions } from "../../model/options";
import { nameOfMark, newMark } from "./marks";

it("begins every shape with something that can be seen", () => {
  for (const { value } of MARKS) {
    const m = newMark(value);
    expect(Object.keys(m).sort()).toEqual(Object.keys(MARK).sort());
    expect([m.wide, m.y].some(Boolean), value).toBe(true);
  }
  expect(nameOfMark(newMark("scribble"))).toBe("Loop by hand");
});

it("writes a formula of one shape and keeps the others", () => {
  const w = whole({ text: "Hi", marks: [{ shape: "tick" }, { shape: "box", wide: "w" }] });
  const slot = markSlots(1).find((s) => s.key === "mark-wide")!;
  expect(slot.now(w)).toBe("w");
  expect(slot.put(w, "w + 1").marks?.map((m) => [m.shape, m.wide])).toEqual([
    ["tick", ""],
    ["box", "w + 1"],
  ]);
});

it("names the words that a choice of the AI is about", () => {
  expect(whoOptions([0, 2]).options[0].label).toBe("Words 1, 3");
  expect(whoOptions(["grow"]).options[0].label).toBe('Word "grow"');
});
