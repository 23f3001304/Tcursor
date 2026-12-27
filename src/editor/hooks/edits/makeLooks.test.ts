import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp, Look } from "../../../shared/edit";
import { entryOf, mixOf } from "../../../shared/looks/catalog";
import { look } from "../../../shared/looks/look.fixture";
import { DOC, editsFor } from "../../shell/shellFixture";
import { FIRST_TEXT } from "../../../shared/words/recipes";
import { LOOK_THINGS, MIX_THINGS, READY_THINGS, TEXT_THINGS } from "../../timeline/model/lookThings";

const DUR = 20_000;
let doc: EditDoc;
let ops: EditOp[];
let picks: readonly string[];
let now: number;
const see = vi.fn();

function apply(looks: Look[], op: EditOp): Look[] {
  const next = () => `look${looks.length}`;
  switch (op.op) {
    case "batch":
      return op.ops.reduce(apply, looks);
    case "add_look": {
      const { look: key, start_ms, end_ms, layer, rect, whole } = op;
      const more = { layer: layer ?? 0, whole: !!whole, ...(rect && { rect }) };
      return [...looks, look(next(), key, start_ms, end_ms, more)];
    }
    case "add_mix":
      return mixOf(op.mix)!.parts.reduce(
        (all, q) => [...all, look(`look${all.length}`, q.look, op.start_ms, op.end_ms)],
        looks,
      );
    case "update_look":
      return looks.map((k) => (k.id === op.id ? ({ ...k, ...op } as unknown as Look) : k));
    case "remove_look":
      return looks.filter((k) => k.id !== op.id);
    default:
      return looks;
  }
}

const edits = editsFor(DOC, {
  apply: async (op) => {
    ops.push(op);
    doc = { ...doc, looks: apply(doc.looks, op) };
    return doc;
  },
  doc: () => doc,
  time: () => now,
  dur: () => DUR,
  picks: () => picks,
  pick: (ids) => void (picks = ids),
  look: see,
  view: () => ({ cx: 0.25, cy: 0.5, scale: 2 }),
});
const { looks } = edits;
const thing = (key: string) => [...LOOK_THINGS, ...MIX_THINGS].find((t) => t.look === key)!;

beforeEach(() => {
  doc = { ...DOC, zooms: [], looks: [] };
  [ops, picks, now] = [[], [], 3000];
  see.mockClear();
});

describe("adding an effect", () => {
  it("starts at the playhead, lasts its natural length and is picked", async () => {
    await edits.add(thing("tilt"));
    const end_ms = 3000 + entryOf("tilt")!.secs * 1000;
    expect(ops).toEqual([{ op: "add_look", look: "tilt", start_ms: 3000, end_ms, layer: 0 }]);
    expect(picks).toEqual(["look0"]);
  });

  it("ends with the video, and takes the next free row", async () => {
    doc.looks = [look("a", "sticker", 15_000, 20_000)];
    now = 19_500;
    await edits.add(thing("tilt"));
    expect(ops[0]).toMatchObject({ start_ms: DUR - entryOf("tilt")!.secs * 1000, end_ms: DUR, layer: 1 });
  });

  it("puts the box of a point-out effect in the middle of what is seen", async () => {
    await edits.add(thing("circle"));
    expect(ops[0]).toMatchObject({ look: "circle", rect: [0.19, 0.46, 0.12, 0.08] });
  });

  it("starts a change-over exactly where the next clip starts, when one is near", async () => {
    const clip = (id: string, a: number, b: number) => ({
      id,
      src_in_ms: a,
      src_out_ms: b,
      transition_in_ms: 0,
    });
    doc.clips = [clip("a", 0, 4000), clip("b", 4000, DUR)];
    await edits.add(thing("page-turn"));
    expect(ops[0]).toMatchObject({ look: "page-turn", start_ms: 4000 });
    now = 9000;
    await edits.add(thing("page-turn"));
    expect(ops[1]).toMatchObject({ start_ms: 9000 });
    now = 3700;
    await edits.add(READY_THINGS.find((t) => t.name === "Dive")!);
    expect(ops[2]).toMatchObject({ look: "made-cut", start_ms: 4000, made: { like: "dive" } });
  });

  it("makes a text from a ready one, and from the usual one when none is named", async () => {
    const [ready] = [...TEXT_THINGS].reverse();
    await edits.add(ready);
    await looks.add("free-text");
    expect(ops).toMatchObject([
      { look: "free-text", start_ms: 3000, end_ms: 3000 + ready.len, words: { like: ready.like } },
      { look: "free-text", words: { like: FIRST_TEXT.key } },
    ]);
  });

  it("does nothing for a name it does not know", async () => {
    expect(await looks.add("from-the-future")).toEqual([]);
    expect(ops).toEqual([]);
  });

  it("adds a mix whole, picks all of it and gives its boxes a place", async () => {
    await edits.add(thing("spot"));
    expect(ops[0]).toMatchObject({ op: "add_mix", mix: "spot", start_ms: 3000 });
    expect(picks).toHaveLength(mixOf("spot")!.parts.length);
    expect(doc.looks.find((k) => k.look === "circle")?.rect).toEqual([0.19, 0.46, 0.12, 0.08]);
  });
});

describe("effects for the whole video", () => {
  it("are on from start to end at once", async () => {
    await edits.add(thing("confetti"));
    expect(ops).toMatchObject([{ op: "add_look", look: "confetti", whole: true }]);
    expect(picks).toEqual(["look0"]);
  });

  it("go next to the ones that are on, and are only picked when they are on already", async () => {
    doc.looks = [look("a", "confetti", 0, 1000, { whole: true })];
    await edits.add(thing("sparks"));
    await edits.add(thing("sunlight"));
    expect(doc.looks.map((k) => k.look)).toEqual(["confetti", "sparks", "sunlight"]);
    await edits.add(thing("confetti"));
    expect(ops).toHaveLength(2);
    expect(picks).toEqual(["a"]);
  });

  it("leave the others on when a block is made whole", async () => {
    doc.looks = [look("a", "tilt", 0, 1000, { whole: true }), look("b", "close-up", 2000, 6000)];
    await looks.setWhole("b", true);
    expect(ops).toEqual([{ op: "update_look", id: "b", whole: true }]);
  });

  it("go back to where they were on the timeline, on a free row", async () => {
    doc.looks = [look("a", "tilt", 2000, 6000, { whole: true }), look("b", "circle", 0, 9000)];
    await looks.setWhole("a", false);
    expect(ops).toEqual([
      { op: "update_look", id: "a", whole: false, start_ms: 2000, end_ms: 6000, layer: 1 },
    ]);
    await looks.setWhole("a", false);
    expect(ops).toHaveLength(1);
  });
});

describe("changing an effect", () => {
  it("takes the length of the new one when it had its natural length", async () => {
    const len = entryOf("tilt")!.secs * 1000;
    doc.looks = [look("a", "tilt", 1000, 1000 + len), look("b", "tilt", 1000, 1700)];
    await looks.swap(["a", "b"], "glass-block");
    expect(ops).toEqual([
      {
        op: "batch",
        ops: [
          {
            op: "update_look",
            id: "a",
            look: "glass-block",
            end_ms: 1000 + entryOf("glass-block")!.secs * 1000,
          },
          { op: "update_look", id: "b", look: "glass-block" },
        ],
      },
    ]);
  });

  it("gives a box to one that needs it", async () => {
    doc.looks = [look("a", "magnifier", 1000, 1700)];
    await looks.swap(["a"], "circle");
    expect(ops[0]).toMatchObject({ look: "circle", rect: [0.19, 0.46, 0.12, 0.08] });
  });

  it("resets the settings and the strength, not the place in time or the box", async () => {
    doc.looks = [look("a", "tilt", 1000, 5000, { strength: 0.9, set: { shine: 0.1 } })];
    await looks.reset(["a"]);
    const set = Object.fromEntries(entryOf("tilt")!.set.map((s) => [s.key, null]));
    expect(ops).toEqual([{ op: "update_look", id: "a", strength: 0.6, set, parts: [], stills: [] }]);
  });

  it("brings one to the front of everything it meets", async () => {
    doc.looks = [look("a", "tilt", 0, 4000), look("b", "close-up", 1000, 5000, { layer: 1 })];
    await looks.front("a");
    expect(ops).toEqual([{ op: "update_look", id: "a", layer: 2 }]);
  });
});

it("copies an effect like everything else", async () => {
  doc.looks = [look("a", "tilt", 0, 4000)];
  await edits.duplicate(["a"]);
  expect(ops).toEqual([{ op: "duplicate", items: [{ id: "a", start_ms: 4000, layer: 0 }] }]);
});
