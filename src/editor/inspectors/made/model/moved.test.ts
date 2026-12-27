import { describe, expect, it } from "vitest";
import { look } from "../../../../shared/looks/look.fixture";
import type { Knob, Made } from "../../../../shared/made/types";
import { madeChange } from "./moved";

const knob = (key: string): Knob => ({ key, name: key, from: 0, to: 1, at: 0.5 });
const made: Made = {
  name: "A",
  on: "picture",
  come: 0.5,
  go: 0.5,
  ease: "smooth",
  knobs: [knob("far"), knob("near")],
  parts: [{ pixels: { gain: "far + near" } }],
};
const k = look("k", "made-picture", 0, 1000, { made, set: { far: 0.8 } });

describe("a change of the sliders", () => {
  it("takes the value along when only the short name is another", () => {
    const knobs = [knob("deep"), knob("near")];
    expect(madeChange(k, { knobs })).toEqual({ made: { knobs }, set: { far: null, deep: 0.8 } });
  });

  it("leaves nothing behind of a slider that is gone", () => {
    const knobs = [knob("near")];
    expect(madeChange(k, { knobs })).toEqual({ made: { knobs }, set: { far: null } });
  });

  it("says nothing about sliders that stay, or that were never moved", () => {
    expect(madeChange(k, { name: "B" })).toEqual({ made: { name: "B" } });
    const knobs = [knob("far"), knob("other")];
    expect(madeChange(k, { knobs })).toEqual({ made: { knobs } });
  });
});
