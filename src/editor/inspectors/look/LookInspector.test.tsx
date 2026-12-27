// @vitest-environment jsdom
import { act } from "react";
import { describe, expect, it, vi } from "vitest";
import type { EditOp, Look } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { look } from "../../../shared/looks/look.fixture";
import { editsFor } from "../../shell/shellFixture";
import {
  button,
  choose,
  docWith,
  flip,
  fromPicker,
  key,
  lit,
  named,
  open,
  ops,
  press,
  shownAt,
  slider,
  text,
  type,
  useItemPage,
} from "../parts/itemFixture";
import { swapsFor } from "./LookInspector";

useItemPage();

const made: EditOp[] = [];
const show = (looks: Look[], ids = [looks[0].id], more: Parameters<typeof open>[2] = {}) => {
  made.length = 0;
  const doc = docWith({ looks });
  const edits = editsFor(doc, {
    apply: async (op) => {
      made.push(op);
      return doc;
    },
    picks: () => ids,
  });
  open({ looks }, ids, { edits, ...more });
};
const k = (name: string, over: Partial<Look> = {}) => look("k", name, 1000, 5000, over);

describe("the words of a ready-made look", () => {
  it("can be faded, lit, sized and moved, and the picture behind them dimmed", () => {
    show([k("poster", { stand: { alpha: 0.5 } })]);
    expect(shownAt("Opacity")).toBe(50);
    key("Opacity", "ArrowLeft");
    key("Brightness", "ArrowRight");
    key("Size", "ArrowRight");
    key("Dim the picture", "End");
    press("Place");
    key("Left and right", "ArrowRight");
    key("Turn", "ArrowLeft");
    const all = ops.map((o) => o.op === "update_look" && o.stand);
    expect(all).toEqual([
      { alpha: 0.49 },
      { light: 1.01 },
      { size: 1.01 },
      { dark: 1 },
      { at: [0.01, 0] },
      { turn: -1 },
    ]);
  });

  it("begin with what the look does to the picture", () => {
    show([k("title")]);
    expect(shownAt("Dim the picture")).toBe(Math.round((entryOf("title")!.behind?.dark ?? 0) * 100));
  });

  it("have a page of their own when they are free, and others have no words to move", () => {
    show([k("tilt")]);
    expect(slider("Opacity")).toBeNull();
  });
});

describe("the page of an effect", () => {
  it("says what it does and shows its settings with the values it has", () => {
    show([k("tilt", { strength: 0.8 })]);
    expect(text()).toContain(entryOf("tilt")!.say);
    expect(shownAt("Strength")).toBe(80);
    expect(lit("Seen from")).toEqual(["Above"]);
  });

  it("has no strength for one that does not know any", () => {
    show([k("carousel")]);
    expect(slider("Strength")).toBeNull();
  });

  it("changes one setting at a time", () => {
    show([k("tilt")]);
    choose("Seen from", "Below");
    expect(ops).toEqual([{ op: "update_look", id: "k", set: { from: "below" } }]);
  });

  it("keeps only the colour a drag through the colour window stops at", () => {
    vi.useFakeTimers();
    show([k("circle")]);
    const field = document.querySelector('input[type="color"]')!;
    for (const hex of ["#101010", "#202020", "#303030"]) type(field as HTMLElement, hex, false);
    expect(ops).toEqual([]);
    act(() => void vi.advanceTimersByTime(500));
    vi.useRealTimers();
    expect(ops).toEqual([{ op: "update_look", id: "k", set: { colour: "#303030" } }]);
  });

  it("changes a slider by keys", () => {
    show([k("tilt")]);
    key("Strength", "ArrowRight");
    expect(ops).toEqual([{ op: "update_look", id: "k", strength: 0.61 }]);
  });

  it("shows a setting only while the one it hangs on holds", () => {
    show([k("confetti")]);
    expect(named("Colour")).toBeNull();
    show([k("confetti", { set: { set: "your-colour" } })]);
    expect(named("Colour")).not.toBeNull();
  });

  it("rewrites its words", () => {
    show([k("word-by-word")]);
    type(document.querySelector("textarea")!, "Hello there");
    expect(ops[ops.length - 1]).toEqual({ op: "update_look", id: "k", set: { text: "Hello there" } });
  });
});

describe("where it goes", () => {
  it("can follow the pointer or stay in a box", () => {
    show([k("circle")]);
    choose("Place", "My box");
    expect(ops[0]).toEqual({ op: "update_look", id: "k", rect: [0.38, 0.42, 0.24, 0.16] });
    show([k("circle", { rect: [0.1, 0.1, 0.2, 0.2] })]);
    choose("Place", "The pointer");
    expect(ops[1]).toEqual({ op: "update_look", id: "k", rect: null });
  });

  it("takes up to seven parts, a new one next to the last", () => {
    const part = (x: number): [number, number, number, number] => [x, 0.1, 0.2, 0.2];
    show([k("layers", { parts: [part(0.1)] })]);
    press("Add a box");
    expect(ops[0]).toMatchObject({
      parts: [part(0.1), [expect.closeTo(0.18), expect.closeTo(0.18), 0.2, 0.2]],
    });
    show([k("layers", { parts: Array.from({ length: 7 }, (_, i) => part(i / 10)) })]);
    expect(button("Add a box")).toBeUndefined();
  });

  it("takes up to four moments from the playhead", () => {
    const onSeek = vi.fn();
    const at = { timeMsRef: { current: 2500 }, thumbs: ["a.jpg", "b.jpg"], onSeek };
    show([k("carousel", { stills: [500] })], ["k"], at);
    act(() => document.querySelector<HTMLElement>('[aria-label="Go to 0:01"]')!.click());
    expect(onSeek).toHaveBeenCalledWith(500);
    act(() => document.querySelector<HTMLElement>('[aria-label="Add this moment"]')!.click());
    act(() => document.querySelector<HTMLElement>('[aria-label="Remove 0:01"]')!.click());
    expect(ops).toMatchObject([{ stills: [500, 2500] }, { stills: [] }]);
    show([k("carousel", { stills: [1, 2, 3, 4] })]);
    expect(document.querySelector('[aria-label="Add this moment"]')).toBeNull();
  });
});

describe("the rest of the page", () => {
  it("puts it on for the whole video, and hides the times then", async () => {
    show([k("tilt")]);
    expect(named("Start")).not.toBeNull();
    await act(async () => flip("Whole video"));
    expect(made).toEqual([{ op: "update_look", id: "k", whole: true }]);
    show([k("tilt", { whole: true })]);
    expect(named("Start")).toBeNull();
  });

  it("has no whole video for a change-over", () => {
    show([k("page-turn")]);
    expect(text()).not.toContain("Whole video");
  });

  it("swaps for one of the same group and place", async () => {
    expect(swapsFor("tilt").every((e) => e.group === "depth" && e.place === "depth")).toBe(true);
    show([k("tilt")]);
    fromPicker("Swap for another effect", "Glass block");
    await act(async () => {});
    expect(made[0]).toMatchObject({ op: "update_look", id: "k", look: "glass-block" });
  });

  it("resets only what was changed, and can be removed", async () => {
    show([k("tilt")]);
    expect(button("Reset")!.hasAttribute("disabled")).toBe(true);
    show([k("tilt", { strength: 1 })]);
    await act(async () => button("Reset")!.click());
    await act(async () => button("Remove")!.click());
    expect(made).toMatchObject([{ strength: 0.6 }, { op: "remove_look", id: "k" }]);
  });

  it("says which change-over covers it and brings it to the front", async () => {
    show([k("tilt"), look("o", "close-up", 2000, 9000, { layer: 1 })]);
    expect(text()).not.toContain("covers");
    show([k("burn"), look("o", "melt", 2000, 9000, { layer: 1 })]);
    expect(text()).toContain("Melt covers a part of this");
    await act(async () => button("Show this one instead")!.click());
    expect(made).toEqual([{ op: "update_look", id: "k", layer: 2 }]);
  });

  it("does not break on an effect from a newer version", () => {
    show([k("from-the-future")]);
    expect(text()).toContain("does not know this effect");
  });
});

describe("several at once", () => {
  it("change together, but keep their own place", () => {
    show([k("circle"), look("m", "circle", 6000, 8000)], ["k", "m"]);
    choose("Shape", "Box");
    expect(ops[0]).toMatchObject({ op: "batch", ops: [{ id: "k" }, { id: "m" }] });
    expect(named("Place")).toBeNull();
    expect(named("Start")).toBeNull();
  });

  it("are listed when they differ, and one can be picked out", () => {
    const pick = vi.fn();
    show([k("circle"), look("m", "tilt", 6000, 8000)], ["k", "m"], { picks: { pick } });
    act(() => button("Tilt0:06")!.click());
    expect(pick).toHaveBeenCalledWith(["m"]);
  });
});
