// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp, FilmObject } from "../../../shared/edit";
import type { Lit } from "../../../shared/ipc/objects";
import { usePicking, type Picking } from "./usePicking";

const asked: { object: FilmObject; corners: boolean; answer: (v: Lit) => void; fail: (e: string) => void }[] =
  [];
vi.mock("../../../shared/ipc/objects", () => ({
  objectGlimpse: (_folder: string, object: FilmObject, corners: boolean) =>
    new Promise<Lit>((answer, fail) => asked.push({ object, corners, answer, fail })),
}));

const CHART: FilmObject = {
  id: "o1",
  name: "Chart",
  of: "screen",
  kind: "thing",
  at_ms: 4000,
  points: [[0.5, 0.5, 1]],
  start_ms: 0,
  end_ms: 9000,
};
const doc = {
  clip_ms: 9000,
  looks: [{ id: "look1", look: "tilt" }],
  effects: [],
  objects: [CHART],
} as unknown as EditDoc;
const ops: EditOp[] = [];
const seeks: number[] = [];
let now = 1000;
let root: Root;
let p: Picking;

function Probe({ sel }: { sel: string | null }) {
  p = usePicking({
    folder: "C:/p",
    doc,
    sel,
    now: () => now,
    onSeek: (ms) => void (now = seeks[seeks.push(ms) - 1]),
    onStill: () => {},
    applyOp: async (op) => {
      ops.push(op);
      return doc;
    },
  });
  return null;
}
const show = (sel: string | null) => act(() => root.render(<Probe sel={sel} />));
const answer = (over: Partial<Lit> = {}) =>
  act(async () => {
    const last = asked[asked.length - 1];
    last.answer({ object: last.object, shape: "data:x", ...over });
  });

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  asked.length = ops.length = seeks.length = 0;
  now = 1000;
  root = createRoot(document.createElement("div"));
  show("look1");
});
afterEach(() => act(() => root.unmount()));

describe("showing what an effect is for", () => {
  it("finds nothing in a scene, which has no recording", () => {
    act(() => p.begin(["look1"], false));
    now = 9500;
    act(() => p.point([0.2, 0.2], true));
    expect(asked).toHaveLength(0);
    expect(p.pick?.why).toContain("no recording");
    act(() => p.done());
    expect(ops).toHaveLength(0);
  });

  it("takes a click, adds and takes away with others, and keeps it all in one step", async () => {
    act(() => p.begin(["look1"], true));
    act(() => p.point([0.2, 0.2], true));
    await answer();
    act(() => p.point([0.4, 0.2], true));
    await answer();
    act(() => p.point([0.3, 0.3], false));
    expect(p.pick?.busy).toBe(true);
    await answer();
    expect(asked[2].object.points).toEqual([
      [0.2, 0.2, 1],
      [0.4, 0.2, 1],
      [0.3, 0.3, 0],
    ]);
    act(() => p.change({ name: " Shoe " }));
    act(() => p.done());
    expect(ops).toHaveLength(1);
    expect(ops[0]).toMatchObject({
      op: "batch",
      ops: [
        { op: "add_object", name: "Shoe", kind: "thing", at_ms: 1000 },
        { op: "update_look", id: "look1", only: { object: "o2", rest: true } },
      ],
    });
    expect(p.pick).toBeNull();
  });

  it("begins anew at another moment", async () => {
    act(() => p.begin(["look1"], false));
    act(() => p.point([0.2, 0.2], true));
    await answer();
    now = 3000;
    act(() => p.point([0.6, 0.6], true));
    expect(asked[1].object).toMatchObject({ at_ms: 3000, points: [[0.6, 0.6, 1]] });
  });

  describe("after a click that found a card", () => {
    const card = async () => {
      act(() => p.begin(["look1"], false));
      act(() => p.point([0.2, 0.2], true));
      const rect = [0.1, 0.1, 0.3, 0.3] as FilmObject["rect"];
      const { at_ms, of } = asked[0].object;
      await answer({ object: { ...CHART, at_ms, of, kind: "box", points: [], rect }, shape: null });
      expect(p.pick).toMatchObject({ why: "", draft: { kind: "box" } });
    };

    it("takes another click on it for something on the card", async () => {
      await card();
      act(() => p.point([0.3, 0.3], false));
      expect(asked[1].object).toMatchObject({
        kind: "thing",
        points: [
          [0.2, 0.2, 1],
          [0.3, 0.3, 0],
        ],
      });
    });

    it("begins anew with a click beside it, and has nothing to take away there", async () => {
      await card();
      act(() => p.point([0.8, 0.8], false));
      expect(asked).toHaveLength(1);
      act(() => p.point([0.8, 0.8], true));
      expect(asked[1].object.points).toEqual([[0.8, 0.8, 1]]);
    });

    it("forgets the click once a box is drawn", async () => {
      await card();
      act(() => p.box([0.1, 0.1, 0.3, 0.3]));
      await answer({ shape: null });
      act(() => p.point([0.3, 0.3], true));
      expect(asked[2].object.points).toEqual([[0.3, 0.3, 1]]);
    });
  });

  it("believes only the last question", async () => {
    act(() => p.begin(["look1"], false));
    act(() => p.point([0.2, 0.2], true));
    act(() => p.box([0.5, 0.5, 0.1, 0.1]));
    await act(async () => asked[0].answer({ object: asked[0].object, shape: "data:old" }));
    expect(p.pick).toMatchObject({ shape: null, busy: true });
    await answer({ shape: null });
    expect(p.pick).toMatchObject({ busy: false, draft: { kind: "box" } });
  });

  it("says why when nothing was found, and keeps nothing then", async () => {
    act(() => p.begin(["look1"], false));
    act(() => p.point([0.2, 0.2], true));
    await answer({ shape: null });
    expect(p.pick?.why).toContain("Nothing was found");
    act(() => p.person());
    await act(async () => asked[1].fail("The models are not here."));
    expect(p.pick?.why).toBe("The models are not here.");
    act(() => p.done());
    expect(ops).toHaveLength(0);
  });

  it("goes to where an object was found to change it", async () => {
    act(() => p.begin(["look1"], true, "o1"));
    expect(seeks).toEqual([4000]);
    await answer();
    act(() => p.point([0.7, 0.5], true));
    await answer();
    act(() => p.done());
    expect(ops[0]).toMatchObject({ op: "update_object", id: "o1", name: "Chart" });
    expect((ops[0] as { points: unknown[] }).points).toHaveLength(2);
  });

  it("ends when something else is picked, or with Escape", () => {
    act(() => p.begin(["look1"], false));
    show("look2");
    expect(p.pick).toBeNull();
    show("look1");
    act(() => p.begin(["look1"], false));
    act(() => void window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
    expect(p.pick).toBeNull();
  });
});
