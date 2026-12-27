import { describe, expect, it } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { blocksOf, hintId, overBlocks, seenAt, TRIM_IN, TRIM_OUT, type Block } from "./blocks";

const empty = {
  zooms: [],
  effects: [],
  texts: [],
  captions: [],
  layout: [],
  camera_moves: [],
  cuts: [],
  speed: [],
  clips: [],
  trim: { in_ms: 0, out_ms: 0 },
};
const doc = (over: object) => ({ ...empty, ...over }) as unknown as EditDoc;
const fx = (id: string, s: number, e: number, layer = 0) => ({
  id,
  kind: "blur",
  start_ms: s,
  end_ms: e,
  layer,
});
const rowsOf = (d: EditDoc) => Object.fromEntries(blocksOf(d, 20_000).map((b) => [b.id, b.row]));

describe("blocksOf", () => {
  it("shows an untouched recording as film with an empty handle at each end", () => {
    expect(blocksOf(doc({}), 20_000).map((b) => [b.id, b.s, b.e])).toEqual([
      [TRIM_IN, 0, 0],
      [TRIM_OUT, 20_000, 20_000],
    ]);
  });

  it("covers what the trim leaves out", () => {
    const got = blocksOf(doc({ trim: { in_ms: 1500, out_ms: 9000 } }), 20_000);
    expect(got.map((b) => [b.s, b.e])).toEqual([
      [0, 1500],
      [9000, 20_000],
    ]);
  });

  it("drops the trim handles once the film is split, and numbers clips in playing order", () => {
    const clips = [
      { id: "b", src_in_ms: 5000, src_out_ms: 9000, transition_in_ms: 0 },
      { id: "a", src_in_ms: 0, src_out_ms: 5000, transition_in_ms: 0 },
    ];
    expect(blocksOf(doc({ clips }), 20_000).map((b) => [b.id, b.label])).toEqual([
      ["b", "1"],
      ["a", "2"],
    ]);
  });

  it("keeps every effect on its own row and only moves one that would hide another", () => {
    const effects = [fx("a", 0, 4000), fx("b", 2000, 6000), fx("c", 7000, 8000), fx("d", 0, 9000, 3)];
    expect(rowsOf(doc({ effects }))).toMatchObject({ a: 0, b: 1, c: 0, d: 3 });
  });

  it("puts titles and effects on the same rows, so neither covers the other", () => {
    const texts = [{ id: "t", kind: "title", text: "Hello\nthere", start_ms: 1000, end_ms: 3000 }];
    const got = blocksOf(doc({ effects: [fx("a", 0, 4000)], texts }), 20_000);
    expect(got.find((b) => b.id === "t")).toMatchObject({ row: 1, track: "effect", label: "Hello" });
  });

  it("gives touching blocks one row", () => {
    expect(rowsOf(doc({ effects: [fx("a", 0, 4000), fx("b", 4000, 6000)] }))).toMatchObject({ a: 0, b: 0 });
  });
});

describe("seenAt", () => {
  const zoom = { kind: "zoom", s: 4000, e: 8000, rampIn: 500, rampOut: 700 } as Block;

  it("stays where it is when the block is already on screen", () => {
    expect(seenAt(zoom, 6000, 4000)).toBeNull();
  });

  it("goes to the clicked time, but never to a moment where the block is still coming or going", () => {
    expect([4100, 6000, 7900].map((t) => seenAt(zoom, t, 0))).toEqual([4500, 6000, 7300]);
    expect(seenAt({ ...zoom, rampIn: 3000, rampOut: 3000 }, 4100, 0)).toBe(6000);
  });

  it("goes nowhere for a cut, which is not in the video", () => {
    expect(seenAt({ ...zoom, kind: "cut" }, 6000, 0)).toBeNull();
  });
});

it("leaves the name to the block a hint lies over", () => {
  const [mask] = blocksOf(doc({ effects: [fx("a", 0, 900)] }), 20_000).filter((b) => b.id === "a");
  const hints = [
    { ...mask, id: hintId("a"), label: "Text" },
    { ...mask, id: hintId("b"), label: "Tilt" },
  ];
  expect(overBlocks(hints, [mask]).map((h) => h.label)).toEqual(["", "Tilt"]);
});
