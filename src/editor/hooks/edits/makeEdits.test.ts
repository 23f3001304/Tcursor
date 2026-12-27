import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp, Zoom } from "../../../shared/edit";
import { DOC } from "../../shell/shellFixture";
import { thingOf } from "../../timeline/model/things";
import { makeEdits, type EditIo } from "./makeEdits";

const zoom = (id: string, start_ms: number, end_ms: number): Zoom => ({
  ...DOC.zooms[0],
  id,
  start_ms,
  end_ms,
});
let doc: EditDoc;
let picks: readonly string[];
let ops: EditOp[];
let n = 0;

function apply(d: EditDoc, op: EditOp): EditDoc {
  const { zooms } = d;
  switch (op.op) {
    case "batch":
      return op.ops.reduce(apply, d);
    case "add_zoom":
      return { ...d, zooms: [...zooms, zoom(`new${n++}`, op.at_ms, op.at_ms + op.dur_ms)] };
    case "update_zoom":
      return { ...d, zooms: zooms.map((z) => (z.id === op.id ? ({ ...z, ...op } as Zoom) : z)) };
    case "remove_zoom":
      return { ...d, zooms: zooms.filter((z) => z.id !== op.id) };
    case "duplicate":
      return {
        ...d,
        zooms: op.items.reduce((all, c) => {
          const z = zooms.find((q) => q.id === c.id)!;
          return [...all, zoom(`new${n++}`, c.start_ms, c.start_ms + z.end_ms - z.start_ms)];
        }, zooms),
      };
    case "set_speed": {
      const [old] = d.speed;
      const part = (id: string, start_ms: number, end_ms: number, factor: number) => ({
        id,
        start_ms,
        end_ms,
        factor,
      });
      const mine = part("mine", op.start_ms, op.end_ms, op.factor);
      return {
        ...d,
        speed: [{ ...old, end_ms: op.start_ms }, mine, part("tail", op.end_ms, old.end_ms, old.factor)],
      };
    }
    default:
      return d;
  }
}
const io: EditIo = {
  apply: (op) => {
    ops.push(op);
    doc = apply(doc, op);
    return Promise.resolve(doc);
  },
  doc: () => doc,
  time: () => 3000,
  dur: () => 20_000,
  picks: () => picks,
  pick: (ids) => {
    picks = ids;
  },
  say: vi.fn(),
  show: vi.fn(),
  look: vi.fn(),
  view: () => ({ cx: 0.5, cy: 0.5, scale: 1 }),
};
const edits = makeEdits(io);
const spans = () => doc.zooms.map((z) => [z.start_ms, z.end_ms]).sort((a, b) => a[0] - b[0]);

beforeEach(() => {
  doc = { ...DOC, zooms: [zoom("a", 0, 4000), zoom("b", 10_000, 12_000)] };
  picks = [];
  ops = [];
  vi.clearAllMocks();
});

describe("adding", () => {
  it("puts it at the playhead, picks it and brings it into view", async () => {
    const [id] = await edits.add(thingOf("zoom"), 5000);
    expect(picks).toEqual([id]);
    expect(io.show).toHaveBeenCalledWith(expect.objectContaining({ s: 5000, e: 8000 }));
  });
  it("moves the playhead only when the new thing could not be seen from where it was", async () => {
    doc = { ...doc, zooms: [zoom("a", 0, 400)] };
    await edits.add(thingOf("zoom"));
    expect(io.look).not.toHaveBeenCalled();
    await edits.add(thingOf("zoom"), 12_000);
    expect(io.look).toHaveBeenCalledWith(12_000 + DOC.zooms[0].zoom_in_ms);
  });
  it("tells you when there is no room instead of stacking it on another", async () => {
    doc = { ...doc, zooms: [zoom("a", 0, 20_000)] };
    expect(await edits.add(thingOf("zoom"))).toEqual([]);
    expect(ops).toEqual([]);
    expect(io.say).toHaveBeenCalledWith("There is no room for another zoom");
  });
});

describe("adding twice in a hurry", () => {
  it("never puts the second one on top of the first", async () => {
    const slow = makeEdits({
      ...io,
      apply: async (op) => {
        await new Promise((r) => setTimeout(r, 5));
        return io.apply(op);
      },
    });
    doc = { ...doc, zooms: [] };
    await Promise.all([slow.add(thingOf("zoom"), 5000), slow.add(thingOf("zoom"), 5000)]);
    expect(spans()).toEqual([
      [5000, 8000],
      [8000, 11_000],
    ]);
  });
});

it("picks the new speed and not the rest of the older one it was put into", async () => {
  doc = { ...doc, speed: [{ id: "old", start_ms: 0, end_ms: 9000, factor: 2 }] };
  await edits.addRun({ op: "set_speed", start_ms: 3000, end_ms: 5000, factor: 4 });
  expect(doc.speed.map((s) => s.id)).toEqual(["old", "mine", "tail"]);
  expect(picks).toEqual(["mine"]);
});

describe("splitting", () => {
  it.each([
    ["near its start", 1000],
    ["near its end", 3000],
  ])("leaves two parts that meet at the playhead, %s", async (_, t) => {
    picks = ["a"];
    await edits.split(t);
    expect(spans()).toEqual([
      [0, t],
      [t, 4000],
      [10_000, 12_000],
    ]);
  });
  it("splits the recording when nothing is picked", async () => {
    await edits.split(6000);
    expect(ops).toEqual([{ op: "split_at", at_ms: 6000 }]);
  });
  it("refuses a sliver", () => {
    picks = ["a"];
    expect(edits.canSplit(100)).toBe(false);
    expect(edits.canSplit(2000)).toBe(true);
  });
});

it("removes everything picked in one step", async () => {
  picks = ["a", "b"];
  await edits.remove();
  expect(ops).toHaveLength(1);
  expect(doc.zooms).toEqual([]);
  expect(picks).toEqual([]);
});

it("puts a copy in the next free place and picks it", async () => {
  picks = ["a"];
  await edits.duplicate();
  expect(spans()).toEqual([
    [0, 4000],
    [4000, 8000],
    [10_000, 12_000],
  ]);
  expect(picks).toHaveLength(1);
});

it("copies two at once without putting them on top of each other", async () => {
  doc = { ...doc, zooms: [zoom("a", 0, 4000), zoom("b", 4000, 8000)] };
  picks = ["a", "b"];
  await edits.duplicate();
  const all = spans();
  expect(all).toHaveLength(4);
  all.slice(1).forEach(([s], i) => expect(s).toBeGreaterThanOrEqual(all[i][1]));
});

it("copies nothing that the menus offer no copy of", async () => {
  const words = { id: "c1", start_ms: 0, end_ms: 900, text: "Hi", words: [] };
  doc = {
    ...doc,
    captions: [words],
    speed: [{ id: "s1", start_ms: 0, end_ms: 900, factor: 2 }],
  } as unknown as EditDoc;
  picks = ["c1", "s1"];
  await edits.duplicate();
  expect(ops).toEqual([]);
});

it("sends nothing for a drag that ended where it began", async () => {
  const from = edits.blocks().find((b) => b.id === "a")!;
  expect(await edits.change([{ from, to: from }])).toHaveLength(edits.blocks().length);
  expect(ops).toEqual([]);
});
