import { expect, it } from "vitest";
import { spot } from "../../../shared/math/remap.fixture";
import { pickedMask } from "./useStageMask";

it("puts the handles on the piece of a mask that is showing (a moved clip splits it in two)", () => {
  const blur = (from: number, to: number) => ({ ...spot("m", from, to), kind: "blur" as const });
  const list = [spot("s", 0, 9000), blur(0, 1000), blur(7500, 8500)];
  expect(pickedMask(list, "m", 8000)).toBe(list[2]);
  expect(pickedMask(list, "m", 500)).toBe(list[1]);
  expect(pickedMask(list, "m", 5000)).toBe(list[1]);
  expect([pickedMask(list, "s", 500), pickedMask(list, null, 500)]).toEqual([null, null]);
});
