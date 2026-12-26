import { describe, expect, it } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { opsForChanges, removeOps, type Change } from "./blockOps";
import { TRACK_OF, TRIM_IN, TRIM_OUT, type Block, type BlockKind } from "./blocks";

const block = (kind: BlockKind, id: string, s: number, e: number, row = 0): Block => ({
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
const move = (from: Block, over: Partial<Block>): Change => ({ from, to: { ...from, ...over } });
const DUR = 10_000;

describe("opsForChanges", () => {
  it("says nothing when a block was picked up and put back", () => {
    const z = block("zoom", "z0", 100, 900);
    expect(opsForChanges([move(z, { s: 100.3, e: 900.2 })], [z], DUR)).toEqual([]);
  });

  it("only sends a row when the block changed rows", () => {
    const fx = block("fx", "f", 0, 1000, 1);
    expect(opsForChanges([move(fx, { s: 500, e: 1500 })], [fx], DUR)).toEqual([
      { op: "update_effect", id: "f", start_ms: 500, end_ms: 1500 },
    ]);
    expect(opsForChanges([move(fx, { row: 3 })], [fx], DUR)).toEqual([
      { op: "update_effect", id: "f", start_ms: 0, end_ms: 1000, layer: 3 },
    ]);
  });

  it("writes each kind in its own words", () => {
    const kinds: BlockKind[] = ["caption", "layout", "cut", "speed", "text", "clip", "cam"];
    const got = kinds.map(
      (k) => opsForChanges([move(block(k, k, 0, 400), { s: 200, e: 600 })], [], DUR)[0].op,
    );
    expect(got).toEqual([
      "update_caption",
      "update_layout_seg",
      "update_cut",
      "update_speed",
      "update_text",
      "update_clip",
      "update_camera_move",
    ]);
  });

  it("trims with both ends, and writes an untouched end as the end of the recording", () => {
    const all = [block("trim", TRIM_IN, 0, 0), block("trim", TRIM_OUT, DUR, DUR)];
    expect(opsForChanges([move(all[0], { e: 1200 })], all, DUR)).toEqual([
      { op: "set_trim", in_ms: 1200, out_ms: 0 },
    ]);
    expect(opsForChanges([move(all[1], { s: 8000 })], [{ ...all[0], e: 700 }, all[1]], DUR)).toEqual([
      { op: "set_trim", in_ms: 700, out_ms: 8000 },
    ]);
  });
});

describe("removeOps", () => {
  const doc = {
    zooms: [{ id: "z" }],
    effects: [{ id: "f", kind: "blur" }],
    layout: [],
    camera_moves: [],
    cuts: [],
    speed: [],
    captions: [],
    texts: [],
    clips: [],
  } as unknown as EditDoc;
  it("removes several things as one step, so one undo brings them back", () => {
    expect(removeOps(doc, ["z", "f", "gone"])).toEqual({
      op: "batch",
      ops: [
        { op: "remove_zoom", id: "z" },
        { op: "remove_effect", id: "f" },
      ],
    });
    expect(removeOps(doc, ["z"])).toEqual({ op: "remove_zoom", id: "z" });
    expect(removeOps(doc, ["gone"])).toBeNull();
  });
});
