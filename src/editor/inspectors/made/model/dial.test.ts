import { expect, it } from "vitest";
import { READY } from "../../../../shared/made/recipes";
import { sliderKeyValue } from "../../../controls/fields/sliderMath";
import { dialOf } from "./dial";

const dial = (from: number, to: number, at: number) => dialOf({ key: "a", name: "A", from, to, at });

it("shows a share in percent and everything else as it is", () => {
  const half = dial(0, 1, 0.45);
  expect([half.min, half.max, half.step, half.shown(0.45), half.kept(45)]).toEqual([0, 100, 1, 45, 0.45]);
  expect(half.text(45)).toBe("45%");
  const far = dial(0.2, 4, 1.8);
  expect([far.step, far.shown(1.8), far.text(1.8)]).toEqual([0.01, 1.8, "1.8"]);
});

it("counts in whole numbers where only those are meant", () => {
  expect(dial(1, 12, 5)).toMatchObject({ min: 1, max: 12, step: 1 });
  expect(dial(1, 3, 1).step).toBe(1);
  expect(dial(-90, 90, 42).step).toBe(1);
  expect(dial(0, 1, 1).text(100)).toBe("100%");
});

it("is fine enough for something tiny", () => {
  const thin = dial(0, 0.004, 0.0009);
  expect(thin.text(thin.shown(0.0009))).toBe("0.09%");
  expect(thin.kept(sliderKeyValue("ArrowRight", 0.09, thin.min, thin.max, thin.step)!)).toBeCloseTo(0.00091);
});

it("gives back what it was given, for every slider there is", () => {
  for (const k of READY.flatMap((r) => r.made.knobs ?? [])) {
    const d = dialOf(k);
    for (const v of [k.from, k.to, k.at]) expect(d.kept(d.shown(v)), `${k.name} ${v}`).toBeCloseTo(v, 6);
  }
});
