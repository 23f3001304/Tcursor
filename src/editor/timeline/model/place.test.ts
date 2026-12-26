import { describe, expect, it } from "vitest";
import type { Block, BlockKind } from "./blocks";
import { TRACK_OF } from "./blocks";
import { fitIn, freeRow, neighbours, room, snapSpan, snapTo, togetherLimits } from "./place";

const block = (id: string, s: number, e: number, kind: BlockKind = "fx", row = 0): Block => ({
  id,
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

describe("fitIn", () => {
  const others = [
    { s: 2000, e: 4000 },
    { s: 5000, e: 9000 },
  ];
  it("keeps the wanted place when it is free", () => {
    expect(fitIn(9500, 1000, others, 12_000)).toBe(9500);
  });
  it("slides to the nearest gap that is long enough, skipping one that is not", () => {
    expect(fitIn(4100, 1500, others, 12_000)).toBe(500);
    expect(fitIn(4100, 900, others, 12_000)).toBe(4100);
  });
  it("never leaves the recording", () => {
    expect(fitIn(20_000, 1000, others, 12_000)).toBe(11_000);
    expect(fitIn(-500, 1000, others, 12_000)).toBe(0);
  });
  it("has no answer when nothing is long enough", () => {
    expect(fitIn(0, 8000, others, 12_000)).toBeNull();
  });
});

describe("neighbours and room", () => {
  const all = [block("a", 0, 1000), block("b", 3000, 4000), block("c", 1500, 2000, "fx", 1)];
  it("only counts blocks on the same row", () => {
    expect(neighbours(all[1], all).map((b) => b.id)).toEqual(["a"]);
    expect(neighbours(all[1], all, 1).map((b) => b.id)).toEqual(["c"]);
  });
  it("lets an edge grow until it meets the next block", () => {
    expect(room({ s: 1200, e: 2000 }, [all[0], all[1]], 9000)).toEqual({ s: 1000, e: 3000 });
  });
  it("keeps cuts off each other but lets them sit on a clip", () => {
    const film = [
      block("cut", 100, 200, "cut"),
      block("speed", 300, 400, "speed"),
      block("clip", 0, 900, "clip"),
    ];
    expect(neighbours(film[0], film).map((b) => b.id)).toEqual(["speed"]);
  });
});

describe("togetherLimits", () => {
  it("moves a group only as far as its tightest member can go", () => {
    const all = [block("a", 1000, 2000), block("b", 3000, 4000), block("stop", 4500, 5000)];
    expect(togetherLimits(all.slice(0, 2), all, 9000)).toEqual([-1000, 500]);
  });
});

describe("snapping", () => {
  it("takes the closest mark within reach", () => {
    expect(snapTo(1040, [1000, 1050, 3000], 60)).toBe(1050);
    expect(snapTo(1200, [1000], 60)).toBeNull();
  });
  it("lines up whichever end of the block is closer", () => {
    expect(snapSpan(1030, 2005, [1000, 2000], 60)).toEqual({ by: -5, at: 2000 });
    expect(snapSpan(1030, 2500, [1000], 60)).toEqual({ by: -30, at: 1000 });
  });
});

describe("freeRow", () => {
  it("is the first row with nothing in the way", () => {
    expect(freeRow({ s: 0, e: 100 }, [block("a", 50, 60), block("b", 0, 40, "fx", 1)])).toBe(2);
  });
});
