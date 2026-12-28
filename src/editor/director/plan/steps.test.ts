import { expect, it } from "vitest";
import { PLAN } from "../way/aiFixture";
import { rowsOfPlan } from "./steps";

it("makes one readable row of each step, with its blocks for the timeline", () => {
  const [zoom, title] = rowsOfPlan(PLAN);
  expect(zoom).toMatchObject({ id: "s1", name: "Closer to the board you click", more: "1 zoom, at 0:04" });
  expect([zoom.mark, zoom.at]).toEqual(["zoom", 4000]);
  expect(title.mark).toBe("effects");
  expect(title.blocks.map((b) => [b.id, b.kind, b.track, b.row, b.s, b.e])).toEqual([
    ["hint-t1", "text", "effect", 0, 0, 3000],
    ["hint-l1", "fx", "effect", 1, 500, 2500],
  ]);
});

it("shows sounds on their own tracks, and music for the whole video without an end", () => {
  const block = (kind: "sound" | "music", from: number, to: number, name: string) => ({
    ...{ kind, id: kind, from, to, name, layer: 0 },
  });
  const blocks = [block("sound", 2600, 3300, "Whoosh"), block("music", 0, 0, "Warm electronic")];
  const step = { id: "s1", why: "It moves", what: "1 sound, music", at_ms: 0, acts: [], blocks };
  const [row] = rowsOfPlan({ note: "", steps: [step] });
  expect(row.mark).toBe("music");
  expect(row.blocks.map((b) => [b.track, b.s, b.e])).toEqual([
    ["sound", 2600, 3300],
    ["music", 0, Infinity],
  ]);
});

it("has words for a step without a block", () => {
  const step = { id: "s1", why: "Fits a phone", what: "new shape", at_ms: 0, acts: [], blocks: [] };
  expect(rowsOfPlan({ note: "", steps: [step] })[0]).toMatchObject({ more: "new shape", mark: "cut" });
});
