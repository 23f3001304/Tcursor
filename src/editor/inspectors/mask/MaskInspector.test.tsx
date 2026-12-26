// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import type { EffectRegion } from "../../../shared/edit";
import { strengthOf } from "../../model/strength";
import { choose, FX, key, lit, named, open, ops, shownAt, useItemPage } from "../parts/itemFixture";
import { coverWith, maskLook, nextEffectId, withSide } from "./maskModel";

useItemPage();
const mask = (over: Partial<EffectRegion> = {}): EffectRegion => ({
  ...FX,
  kind: "blur",
  rect: [0.1, 0.2, 0.3, 0.4],
  ...over,
});

describe("nextEffectId", () => {
  it("counts on from the highest number, the way the editor's core does", () => {
    expect(nextEffectId([mask({ id: "e2" }), mask({ id: "e7" }), mask({ id: "x9" })])).toBe(8);
    expect(nextEffectId([mask({ id: "mine" }), mask({ id: "yours" })])).toBe(2);
    expect(nextEffectId([])).toBe(0);
  });
});

describe("coverWith", () => {
  it("replaces each mask with one of the other kind, in the same place and time", () => {
    const a = mask({ id: "e1", strength: 0.05, roundness: 0.2, layer: 2 });
    const b = mask({ id: "e4", start_ms: 3000, end_ms: 4000, rect: undefined });
    expect(coverWith("pixelate", [a, b], [a, b])).toEqual({
      ids: ["e5", "e6"],
      op: {
        op: "batch",
        ops: [
          { op: "add_effect", kind: "pixelate", start_ms: 0, end_ms: 2000, layer: 2 },
          { op: "add_effect", kind: "pixelate", start_ms: 3000, end_ms: 4000, layer: 0 },
          {
            op: "update_effect",
            id: "e5",
            rect: [0.1, 0.2, 0.3, 0.4],
            strength: 0.05,
            roundness: 0.2,
            fade_in_ms: 200,
            fade_out_ms: 200,
          },
          { op: "update_effect", id: "e6", fade_in_ms: 200, fade_out_ms: 200 },
          { op: "remove_effect", id: "e1" },
          { op: "remove_effect", id: "e4" },
        ],
      },
    });
  });
});

it("maskLook shows the core's defaults for a mask that sets nothing", () => {
  expect(maskLook(mask({ rect: undefined }))).toEqual({
    strength: 47,
    corners: 6,
    soft: 1,
    rect: [0.35, 0.4, 0.3, 0.2],
  });
});

it("withSide changes one side and leaves the rest", () => {
  expect(withSide([0.1, 0.2, 0.3, 0.4], 2, 55)).toEqual([0.1, 0.2, 0.55, 0.4]);
});

describe("the page of a mask", () => {
  it("sets the strength on the same scale as the timeline", () => {
    open({ effects: [mask()] }, ["e1"]);
    key("Strength", "End");
    expect(ops).toEqual([{ op: "update_effect", id: "e1", strength: strengthOf(100) }]);
  });

  it("swaps blur for squares and keeps the new one picked", async () => {
    const pick = vi.fn();
    open({ effects: [mask()] }, ["e1"], { picks: { pick, from: "stage" } });
    expect(lit("Hide with")).toEqual(["Blur"]);
    choose("Hide with", "Blur");
    expect(ops).toEqual([]);
    choose("Hide with", "Squares");
    await act(async () => {});
    expect(ops).toEqual([coverWith("pixelate", [mask()], [mask()]).op]);
    expect(pick).toHaveBeenCalledWith(["e2"], "stage");
  });

  it("gives a highlight darkness instead, starting from the spotlight's", () => {
    open({ effects: [mask({ kind: "highlight" })] }, ["e1"]);
    expect(named("Hide with")).toBeNull();
    expect(shownAt("Darkness")).toBe(70);
    key("Darkness", "Home");
    expect(ops).toEqual([{ op: "update_effect", id: "e1", dim: 0.2 }]);
  });

  it("moves it by numbers, never past the edge of the picture", () => {
    open({ effects: [mask()] }, ["e1"]);
    key("Left", "End");
    key("Width", "End");
    expect(ops).toEqual([
      { op: "update_effect", id: "e1", rect: [0.7, 0.2, 0.3, 0.4] },
      { op: "update_effect", id: "e1", rect: [0.1, 0.2, 0.9, 0.4] },
    ]);
  });

  it("keeps place and time to a single mask", () => {
    open({ effects: [mask(), mask({ id: "e2", start_ms: 4000, end_ms: 5000 })] }, ["e1", "e2"]);
    expect([named("Left"), named("Start")]).toEqual([null, null]);
  });
});
