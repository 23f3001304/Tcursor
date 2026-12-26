import { describe, expect, it } from "vitest";
import type { Block } from "../../model/blocks";
import { LiveBlocks, type SettleInput } from "./live";

const block = (id: string, s: number, e: number, row = 0): Block => ({
  id,
  kind: "fx",
  track: "effect",
  s,
  e,
  row,
  label: "",
  hint: "",
  rampIn: 0,
  rampOut: 0,
});
const input = (over: Partial<SettleInput>): SettleInput => ({
  blocks: [],
  hints: [],
  held: new Set(),
  hovered: null,
  now: 0,
  dt: 1 / 60,
  scale: 0.1,
  still: false,
  delay: () => 0,
  ...over,
});
const run = (live: LiveBlocks, over: Partial<SettleInput>, from: number, frames: number) => {
  let busy = true;
  for (let i = 0; i < frames; i++) busy = live.settle(input({ ...over, now: from + (i * 1000) / 60 }));
  return busy;
};

describe("LiveBlocks", () => {
  it("shows what was there when the editor opened without animating it in", () => {
    const live = new LiveBlocks();
    live.settle(input({ blocks: [block("a", 0, 100)], now: 5000 }));
    expect(live.all.get("a")!.born).toBeLessThan(0);
    live.settle(input({ blocks: [block("a", 0, 100), block("b", 200, 300)], now: 5016 }));
    expect(live.all.get("b")!.born).toBe(5016);
  });

  it("glides to a new place and then goes quiet", () => {
    const live = new LiveBlocks();
    run(live, { blocks: [block("a", 0, 1000)] }, 0, 2);
    run(live, { blocks: [block("a", 4000, 5000, 2)] }, 40, 4);
    const mid = live.all.get("a")!.s;
    expect(mid).toBeGreaterThan(0);
    expect(mid).toBeLessThan(4000);
    expect(run(live, { blocks: [block("a", 4000, 5000, 2)] }, 110, 120)).toBe(false);
    expect(live.all.get("a")).toMatchObject({ s: 4000, e: 5000, row: 2 });
  });

  it("keeps a held block exactly under the pointer", () => {
    const live = new LiveBlocks();
    run(live, { blocks: [block("a", 0, 1000)] }, 0, 2);
    live.settle(input({ blocks: [block("a", 700, 1700)], held: new Set(["a"]), now: 60 }));
    expect(live.all.get("a")!.s).toBe(700);
  });

  it("lets a removed block shrink away before it is forgotten", () => {
    const live = new LiveBlocks();
    run(live, { blocks: [block("a", 0, 1000)] }, 0, 2);
    live.settle(input({ now: 50 }));
    expect(live.all.has("a")).toBe(true);
    live.settle(input({ now: 300 }));
    expect(live.all.has("a")).toBe(false);
  });

  it("does not move anything slowly for someone who asked for less motion", () => {
    const live = new LiveBlocks();
    live.settle(input({ blocks: [block("a", 0, 1000)], still: true }));
    live.settle(input({ blocks: [block("a", 4000, 5000, 1)], still: true, now: 20 }));
    expect(live.all.get("a")).toMatchObject({ s: 4000, row: 1 });
  });
});
