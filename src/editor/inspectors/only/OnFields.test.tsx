// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp, FilmObject, Look } from "../../../shared/edit";
import type { ModelLine } from "../../../shared/ipc/models";
import { writeDisclosure } from "../../controls/Controls";
import type { Objects } from "../../hooks/doc/useObjects";
import type { Pick } from "../../hooks/input/usePicking";
import { models } from "../../hooks/models/modelsFixture";
import { pickedOf } from "../../model/selected";
import { OnItem } from "../../shell/item/OnItem";
import { NO_OBJECTS, NO_PICKING } from "../../shell/objectsFixture";
import { NO_PICKS, shellProps } from "../../shell/shellFixture";
import { docWith, FX } from "../parts/itemFixture";

const ipc = vi.hoisted(() => ({ modelsAll: vi.fn(), modelsFetch: vi.fn() }));
vi.mock("../../../shared/ipc/models", () => ({
  ...ipc,
  onModels: async () => {},
  onModelsFar: async () => {},
}));

const CHART: FilmObject = {
  id: "o1",
  name: "Chart",
  of: "screen",
  kind: "box",
  at_ms: 1000,
  rect: [0.1, 0.1, 0.4, 0.4],
  start_ms: 0,
  end_ms: 9000,
};
const TILT = {
  id: "look1",
  look: "tilt",
  start_ms: 0,
  end_ms: 4000,
  whole: false,
  strength: 1,
  layer: 0,
} as Look;
const PICK: Pick = {
  ids: ["look1"],
  rest: false,
  id: null,
  name: "",
  draft: null,
  shape: null,
  busy: false,
  why: "",
};
const ops: EditOp[] = [];
const begin = vi.fn();
let root: Root;
let box: HTMLDivElement;

function open(
  over: Partial<EditDoc>,
  ids: string[],
  objects: Partial<Objects> = {},
  pick: Pick | null = null,
) {
  const doc = docWith(over);
  const picked = pickedOf(doc, ids)!;
  const p = shellProps({
    doc,
    picks: { ...NO_PICKS, picks: ids, picked },
    objects: { ...NO_OBJECTS, ...objects },
    picking: { ...NO_PICKING, pick, begin },
    hasWebcam: true,
    applyOp: async (op) => {
      ops.push(op);
      return doc;
    },
  });
  act(() => root.render(<OnItem p={p} picked={picked} />));
}
const side = (name: string) =>
  act(() =>
    [...box.querySelectorAll<HTMLElement>('[role="radio"]')].find((b) => b.textContent === name)!.click(),
  );
const lit = () => box.querySelector('[aria-checked="true"]')?.textContent;
const button = (name: string) =>
  [...box.querySelectorAll("button")].find((b) => (b.textContent || b.getAttribute("aria-label")) === name);

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  writeDisclosure("only-edge", true);
  ops.length = 0;
  begin.mockClear();
  box = document.body.appendChild(document.createElement("div"));
  root = createRoot(box);
});
afterEach(() => {
  act(() => root.unmount());
  box.remove();
});

describe("the row that says what an effect is for", () => {
  it("asks to show the first object in the picture", () => {
    open({ looks: [TILT] }, ["look1"]);
    expect(lit()).toBe("Everything");
    side("All but one");
    expect(begin).toHaveBeenCalledWith(["look1"], true);
    expect(ops).toEqual([]);
  });

  it("takes an object that is there at once, and goes back to everything", () => {
    open({ looks: [TILT], objects: [CHART] }, ["look1"]);
    side("One object");
    expect(ops[0]).toEqual({ op: "update_look", id: "look1", only: { object: "o1", rest: false } });
    open({ looks: [{ ...TILT, only: { object: "o1" } }], objects: [CHART] }, ["look1"]);
    expect(box.textContent).toContain("Chart");
    side("Everything");
    expect(ops[1]).toEqual({ op: "update_look", id: "look1", only: null });
  });

  it("changes all picked blocks together", () => {
    open({ looks: [TILT, { ...TILT, id: "look2" }], objects: [CHART] }, ["look1", "look2"]);
    side("One object");
    expect(ops[0]).toMatchObject({ op: "batch", ops: [{ id: "look1" }, { id: "look2" }] });
  });

  it("offers a spotlight the pointer or an object, and no edge", () => {
    open({ effects: [{ ...FX, object: "o1" }], objects: [CHART] }, ["e1"]);
    expect([...box.querySelectorAll('[role="radio"]')].map((b) => b.textContent)).toEqual([
      "The pointer",
      "One object",
    ]);
    expect(box.querySelector('[role="slider"]')).toBeNull();
    side("The pointer");
    expect(ops[0]).toEqual({ op: "update_effect", id: "e1", object: null });
  });

  it("is not on the page of a zoom", () => {
    open({ zooms: docWith({}).zooms, cuts: [{ id: "c1", start_ms: 0, end_ms: 500 }] as EditDoc["cuts"] }, [
      "c1",
    ]);
    expect(box.textContent).toBe("");
  });
});

describe("while an object is looked for", () => {
  const looks = [{ ...TILT, only: { object: "o1", rest: true } }];
  it("says how far it is and can be stopped", () => {
    const stop = vi.fn();
    open({ looks, objects: [CHART] }, ["look1"], {
      now: { id: "o1", line: "Following it", part: 0.42, left_s: 200 },
      stop,
    });
    expect(box.textContent).toContain("Following it, 42%, about 4 min left");
    act(() => button("Stop")!.click());
    expect(stop).toHaveBeenCalled();
  });

  it("says why it was not found and tries again", () => {
    const again = vi.fn();
    open({ looks, objects: [CHART] }, ["look1"], { trouble: [["o1", "The film ended."]], again });
    expect(box.textContent).toContain("The film ended.");
    act(() => button("Try again")!.click());
    expect(again).toHaveBeenCalledWith("o1");
  });
});

describe("showing it in the picture", () => {
  const said = async (finding: Partial<ModelLine>) => {
    ipc.modelsAll.mockResolvedValue(models({ finding }));
    ipc.modelsFetch.mockResolvedValue(models({ finding: { state: "waiting" } }));
    await act(async () => open({ looks: [TILT] }, ["look1"], {}, PICK));
  };

  it("says what the models would add, and how much they are", async () => {
    await said({});
    expect(lit()).toBe("One object");
    expect(box.textContent).toContain("models that you download once");
    expect(button("Me, in the webcam")).toBeUndefined();
    await act(async () => button("Download 176 MB")!.click());
    expect(ipc.modelsFetch).toHaveBeenCalledWith("finding");
    act(() => root.render(null));
    await said({ state: "ready" });
    expect(button("Download 176 MB")).toBeUndefined();
    expect(button("Me, in the webcam")).toBeDefined();
  });

  it("can only be used once something is lit", () => {
    const use = () => button("Use this") as HTMLButtonElement;
    open({ looks: [TILT] }, ["look1"], {}, PICK);
    expect(use().disabled).toBe(true);
    open({ looks: [TILT] }, ["look1"], {}, { ...PICK, draft: CHART });
    expect(use().disabled).toBe(false);
    expect(box.querySelector<HTMLInputElement>("input")!.placeholder).toBe("Object 1");
    expect(box.querySelector('[role="slider"]')!.getAttribute("aria-label")).toBe("Round corners");
  });
});
