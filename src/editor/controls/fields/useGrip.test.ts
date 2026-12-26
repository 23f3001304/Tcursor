import { expect, it } from "vitest";
import { gripShown } from "./useGrip";

const box = { wide: 212, name: 30, value: 48 };

it("the grip shows between the name and the number", () => {
  expect(gripShown(110, box)).toBe(1);
});

it("the grip never stands on the name or on the number", () => {
  expect(gripShown(30, box)).toBe(0);
  for (const x of [170, 180, 195, 205]) expect(gripShown(x, box)).toBe(0);
});

it("the grip shows again at the very end, past the number", () => {
  expect(gripShown(212, box)).toBe(1);
});

it("a slider with no name and no number always shows its grip", () => {
  for (const x of [12, 100, 200]) expect(gripShown(x, { wide: 200, name: 0, value: 0 })).toBe(1);
});
