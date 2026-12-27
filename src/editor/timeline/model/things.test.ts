import { describe, expect, it } from "vitest";
import { addOp, layoutThing, PIECES, SHORTEST_NEW, spotFor, thingOf, thingsFor } from "./things";
import { FIRST_TEXT } from "../../../shared/words/recipes";
import type { Block, BlockKind } from "./blocks";
import { TRACK_OF } from "./blocks";

const block = (kind: BlockKind, s: number, e: number, row = 0): Block => ({
  id: `${kind}${s}`,
  kind,
  track: TRACK_OF[kind],
  s,
  e,
  row,
  label: "",
  hint: "",
  rampIn: 0,
  rampOut: 0,
});
const DUR = 20_000;

describe("spotFor", () => {
  it("shrinks a new zoom to the gap it is put in", () => {
    const blocks = [block("zoom", 0, 4000), block("zoom", 6000, 9000)];
    expect(spotFor(thingOf("zoom"), blocks, DUR, 4500)).toEqual({ s: 4500, e: 6000, row: 0 });
  });
  it("starts after the zoom it was asked for on top of", () => {
    expect(spotFor(thingOf("zoom"), [block("zoom", 0, 4000)], DUR, 1000)).toEqual({
      s: 4000,
      e: 7000,
      row: 0,
    });
  });
  it("moves on when what is left of the gap is too short to see", () => {
    const blocks = [block("zoom", 0, 4000), block("zoom", 4000 + SHORTEST_NEW - 1, 9000)];
    expect(spotFor(thingOf("zoom"), blocks, DUR, 4000)!.s).toBe(9000);
  });
  it("says so when there is no room at all", () => {
    expect(spotFor(thingOf("zoom"), [block("zoom", 0, DUR)], DUR, 1000)).toBeNull();
  });
  it("stacks an effect on the first free row and keeps its length at the end of the video", () => {
    const blocks = [block("fx", 0, DUR), block("text", 15_000, 18_000, 1)];
    expect(spotFor(thingOf("blur"), blocks, DUR, 19_000)).toEqual({ s: 16_000, e: DUR, row: 2 });
  });
  it("fits an effect inside a recording shorter than it", () => {
    expect(spotFor(thingOf("text"), [], 2500, 2000)).toEqual({ s: 0, e: 2500, row: 0 });
  });
});

describe("spotFor a layout", () => {
  it("goes over the layout that fills the video, and never says there is no room", () => {
    const full = [block("layout", 0, DUR)];
    expect(spotFor(thingOf("layout"), full, DUR, 6000)).toEqual({ s: 6000, e: 10_000, row: 1 });
    expect(spotFor(thingOf("layout"), [block("layout", 0, 900)], 900, 100)).toEqual({ s: 0, e: 900, row: 1 });
  });
});

describe("addOp", () => {
  it("writes the layout that was dropped, and what a time card does", () => {
    const spot = { s: 1000, e: 5000, row: 0 };
    expect(addOp(layoutThing("camera"), spot)).toMatchObject({ op: "add_layout_seg", layout: "camera" });
    const span = { start_ms: 1000, end_ms: 5000 };
    expect(PIECES.map((t) => addOp(t, spot))).toEqual([
      { op: "set_speed", ...span, factor: 2 },
      { op: "add_cut", ...span },
    ]);
  });
  it("makes a new text from a ready one", () => {
    const span = { start_ms: 1000, end_ms: 5000 };
    expect(addOp(thingOf("text"), { s: 1000, e: 5000, row: 2 })).toEqual({
      op: "add_look",
      look: "free-text",
      ...span,
      layer: 2,
      words: { like: FIRST_TEXT.key },
    });
  });
  it("writes the row an effect was dropped on", () => {
    expect(addOp(thingOf("blur"), { s: 100.4, e: 4100.4, row: 3 })).toEqual({
      op: "add_effect",
      kind: "blur",
      start_ms: 100,
      end_ms: 4100,
      layer: 3,
    });
  });
});

it("offers camera things only when there is a camera", () => {
  expect(thingsFor(false).some((t) => t.id === "camera")).toBe(false);
  expect(thingsFor(true).some((t) => t.id === "camera")).toBe(true);
});
