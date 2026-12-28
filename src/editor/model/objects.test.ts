import { describe, expect, it } from "vitest";
import type { EditDoc, FilmObject, Look } from "../../shared/edit";
import { keepOps, nextObjectId, onOps, sideOf } from "./objects";

const OBJECT: FilmObject = {
  id: "o4",
  name: "Chart",
  of: "screen",
  kind: "box",
  at_ms: 1200,
  rect: [0.1, 0.1, 0.4, 0.4],
  start_ms: 0,
  end_ms: 9000,
};
const look = (over: Partial<Look>) => ({ id: "look1", look: "tilt", ...over }) as Look;
const doc = (over: Partial<EditDoc>) => ({ looks: [], effects: [], ...over }) as unknown as EditDoc;

describe("what an effect is for", () => {
  it("is everything until it has an object", () => {
    expect(sideOf(undefined)).toBe("all");
    expect(sideOf({ object: "o1" })).toBe("one");
    expect(sideOf({ object: "o1", rest: true })).toBe("rest");
  });

  it("changes and keeps how soft its edge is", () => {
    const d = doc({ looks: [look({ only: { object: "o1", soft: 8 } })] });
    expect(onOps(d, ["look1"], "o4", true)).toEqual([
      { op: "update_look", id: "look1", only: { object: "o4", soft: 8, rest: true } },
    ]);
    expect(onOps(d, ["look1"], null, false)).toEqual([{ op: "update_look", id: "look1", only: null }]);
  });

  it("is an object alone for a spotlight, and nothing for a blur", () => {
    const effects = [
      { id: "e1", kind: "spotlight" },
      { id: "e2", kind: "blur" },
    ] as unknown as EditDoc["effects"];
    expect(onOps(doc({ effects }), ["e1", "e2"], "o4", false)).toEqual([
      { op: "update_effect", id: "e1", object: "o4" },
    ]);
  });
});

describe("an object that was shown in the picture", () => {
  it("gets the number after the highest one, as the engine counts", () => {
    expect(nextObjectId([])).toBe("o1");
    expect(nextObjectId([OBJECT, { ...OBJECT, id: "o2" }])).toBe("o5");
  });

  it("is added together with what is for it, in one step", () => {
    const d = doc({ objects: [OBJECT], looks: [look({})] });
    const draft = {
      ...OBJECT,
      id: "",
      name: "Me",
      of: "cam" as const,
      kind: "person" as const,
      rect: undefined,
    };
    const [add, use] = keepOps(d, ["look1"], { id: null, rest: true, draft });
    expect(add).toMatchObject({ op: "add_object", name: "Me", of: "cam", rect: null });
    expect(add).toMatchObject({ start_ms: 1200, end_ms: 1200 });
    expect(use).toEqual({ op: "update_look", id: "look1", only: { object: "o5", rest: true } });
  });

  it("keeps its time and what is for it when only its shape changes", () => {
    const [change, more] = keepOps(doc({ objects: [OBJECT] }), ["look1"], {
      id: "o4",
      rest: false,
      draft: OBJECT,
    });
    expect(change).toMatchObject({ op: "update_object", id: "o4", rect: OBJECT.rect });
    expect(change).not.toHaveProperty("start_ms");
    expect(more).toBeUndefined();
  });
});
