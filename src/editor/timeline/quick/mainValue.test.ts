import { describe, expect, it } from "vitest";
import type { EffectRegion, Speed, Zoom } from "../../../shared/edit";
import { stored } from "../../../shared/art/art.fixture";
import { look } from "../../../shared/looks/look.fixture";
import type { SelectedClip } from "../../model/selected";
import { strengthOf, strengthShare } from "../../model/strength";
import { mainValue, stepIn } from "./mainValue";

const zoom = (scale: number): SelectedClip => ({ kind: "zoom", zoom: { id: "z", scale } as Zoom });
const speed = (factor: number): SelectedClip => ({ kind: "speed", speed: { id: "s", factor } as Speed });
const effect = (e: Partial<EffectRegion>): SelectedClip => ({
  kind: "mask",
  effect: { id: "f", ...e } as EffectRegion,
});

describe("mainValue", () => {
  it("steps every picked zoom from its own amount", () => {
    const got = mainValue([zoom(1.6), zoom(2)], 0.5)!;
    expect(got.text).toBe("1.6×");
    expect(got.more).toEqual([
      { op: "update_zoom", id: "z", scale: 1.8 },
      { op: "update_zoom", id: "z", scale: 2.2 },
    ]);
  });
  it("changes the size of a graphic, not its strength", () => {
    const g = look("g", "graphic", 0, 4000, { art: stored("bars"), stand: { size: 2 } });
    const got = mainValue([{ kind: "look", look: g }], 0.5)!;
    expect(got).toMatchObject({ name: "Size", text: "200%" });
    expect(got.more).toEqual([{ op: "update_look", id: "g", stand: { size: 2.3 } }]);
  });
  it("stops at the ends", () => {
    expect(mainValue([zoom(4)], 0.5)!.more).toEqual([{ op: "update_zoom", id: "z", scale: 4 }]);
    expect(mainValue([speed(0.5)], 0.5)!.less).toEqual([{ op: "update_speed", id: "s", factor: 0.5 }]);
  });
  it("moves an in-between speed to the next step, not past it", () => {
    expect(stepIn([0.5, 1.5, 2, 4], 1.2, 1)).toBe(1.5);
    expect(stepIn([0.5, 1.5, 2, 4], 1.2, -1)).toBe(0.5);
  });
  it("uses the project's darkness for a highlight that has none of its own", () => {
    expect(mainValue([effect({ kind: "highlight" })], 0.55)).toMatchObject({ name: "Darkness", text: "55%" });
  });
  it("has nothing to step on a caption", () => {
    const caption = { id: "c", start_ms: 0, end_ms: 1, text: "", words: [] };
    expect(mainValue([{ kind: "caption", caption }], 0.5)).toBeNull();
  });
});

it("strength reads the same after a round trip", () => {
  for (const share of [0, 30, 60, 100]) expect(strengthShare(strengthOf(share))).toBeCloseTo(share, -1);
});
