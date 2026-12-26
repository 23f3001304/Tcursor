import { describe, expect, it } from "vitest";
import { TRACK_OF, TRIM_IN, TRIM_OUT, type Block, type BlockKind } from "../../model/blocks";
import { clipUnder, dragEdge, dragTo, marksFor, type DragSpace } from "./drag";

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
const space = (blocks: Block[], over: Partial<DragSpace> = {}): DragSpace => ({
  blocks,
  marks: [],
  near: 100,
  dur: 20_000,
  ...over,
});

describe("dragTo", () => {
  const a = block("a", 1000, 3000);
  const b = block("b", 5000, 9000);

  it("moves a block, and lines it up with a mark close by", () => {
    const got = dragTo(space([a, b], { marks: [5000] }), [a], a, 1950, 0);
    expect([got.moved[0].s, got.moved[0].e, got.guide]).toEqual([3000, 5000, 5000]);
    expect(got.tip).toBe("0:03.0 to 0:05.0");
  });

  it("lands exactly where it is held, on the next free row, and leaves the other block whole", () => {
    const got = dragTo(space([a, b]), [a], a, 5000, 0);
    expect(got.moved).toEqual([{ ...a, s: 6000, e: 8000, row: 1 }]);
    expect(dragTo(space([a, b, block("c", 0, 20_000, "text", 1)]), [a], a, 5000, 0).moved[0].row).toBe(2);
  });

  it("goes to the row it is held over", () => {
    expect(dragTo(space([a, b]), [a], a, 5000, 2).moved[0]).toMatchObject({ s: 6000, row: 2 });
  });

  it("stops at both ends of the video without getting shorter", () => {
    expect(dragTo(space([a]), [a], a, 99_000, 0).moved[0]).toMatchObject({ s: 18_000, e: 20_000 });
    expect(dragTo(space([a]), [a], a, -99_000, 0).moved[0]).toMatchObject({ s: 0, e: 2000 });
  });

  it("moves a layout anywhere over a layout that fills the whole video", () => {
    const base = block("l0", 0, 20_000, "layout");
    const top = block("l1", 4000, 8000, "layout", 1);
    expect(dragTo(space([base, top]), [top], top, 5000, 1).moved).toEqual([{ ...top, s: 9000, e: 13_000 }]);
  });

  it("takes the nearest free place for captions and cuts, which cannot overlap", () => {
    const [c, d] = [block("c", 1000, 3000, "caption"), block("d", 5000, 9000, "caption")];
    expect(dragTo(space([c, d]), [c], c, 5000, 0).moved[0]).toMatchObject({ s: 3000, e: 5000, row: 0 });
    const wall = block("w", 0, 20_000, "caption");
    expect(dragTo(space([c, wall]), [c], c, 4000, 0).moved[0]).toMatchObject({ s: 1000, row: 0 });
  });

  it("moves several as one, stopping when the first of them meets something", () => {
    const c = block("c", 12_000, 13_000);
    const got = dragTo(space([a, b, c]), [a, b], a, 9000, 0);
    expect(got.moved.map((m) => m.s)).toEqual([4000, 8000]);
  });

  it("moves a camera point freely inside the recording", () => {
    const p = block("p", 4000, 4000, "cam");
    expect(dragTo(space([p]), [p], p, -9000, 0).moved[0].s).toBe(0);
  });
});

describe("dragEdge", () => {
  const a = block("a", 1000, 3000);
  const b = block("b", 5000, 9000);

  it("stretches up to the next block and says how long it is", () => {
    const got = dragEdge(space([a, b]), a, "r", 9000);
    expect([got.moved[0].e, got.tip]).toEqual([5000, "4.0 s"]);
  });

  it("cannot be made shorter than can be picked up again", () => {
    expect(dragEdge(space([a]), a, "l", 5000).moved[0].s).toBe(2700);
  });

  it("moves the start and the end of the video without letting them cross", () => {
    const ends = [block(TRIM_IN, 0, 0, "trim"), block(TRIM_OUT, 20_000, 20_000, "trim")];
    expect(dragEdge(space(ends), ends[0], "r", 2000)).toMatchObject({ tip: "Starts at 0:02.0" });
    expect(dragEdge(space(ends), ends[0], "r", 99_000).moved[0].e).toBe(19_500);
    expect(dragEdge(space(ends), ends[1], "l", -99_000).moved[0].s).toBe(500);
  });

  it("does not shrink a block that already overlaps another when it is only touched", () => {
    const over = block("o", 2000, 6000);
    expect(dragEdge(space([a, over]), a, "r", 0).moved[0].e).toBe(3000);
  });
});

describe("helpers", () => {
  it("offers every other edge as a mark, but not the block's own", () => {
    const all = [block("a", 10, 20), block("b", 30, 40)];
    expect(marksFor(all, new Set(["a"]), [77], 100)).toEqual([0, 100, 77, 30, 40]);
  });
  it("finds the clip a dragged clip is held over", () => {
    const clips = [block("a", 0, 100, "clip"), block("b", 100, 200, "clip")];
    expect(clipUnder(clips, "a", 150)?.id).toBe("b");
    expect(clipUnder(clips, "a", 50)).toBeNull();
  });
});
