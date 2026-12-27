// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import type { EditOp } from "../../../shared/edit";
import { editsFor } from "../../shell/shellFixture";
import {
  button,
  choose,
  docWith,
  fromPicker,
  key,
  lit,
  named,
  open,
  ops,
  TEXT,
  type,
  useItemPage,
} from "../parts/itemFixture";

useItemPage();
afterEach(() => vi.useRealTimers());
const words = () => named<HTMLTextAreaElement>("Words")!;

describe("the words of a text", () => {
  it("are written a moment after typing stops", () => {
    vi.useFakeTimers();
    open({ texts: [TEXT] }, ["t1"]);
    type(words(), "Hello there", false);
    expect(words().value).toBe("Hello there");
    expect(ops).toEqual([]);
    act(() => void vi.advanceTimersByTime(400));
    expect(ops).toEqual([{ op: "update_text", id: "t1", text: "Hello there" }]);
  });

  it("are written at once on the way out, and only when they changed", () => {
    open({ texts: [TEXT] }, ["t1"]);
    type(words(), "Hello");
    expect(ops).toEqual([]);
    type(words(), "Bye");
    expect(ops).toEqual([{ op: "update_text", id: "t1", text: "Bye" }]);
  });

  it("go back to the old words even when the new ones are still on their way", () => {
    vi.useFakeTimers();
    open({ texts: [TEXT] }, ["t1"]);
    type(words(), "Hello there", false);
    act(() => void vi.advanceTimersByTime(400));
    type(words(), "Hello");
    expect(ops.map((o) => "text" in o && o.text)).toEqual(["Hello there", "Hello"]);
  });

  it("are not lost when another text is picked while typing", () => {
    open({ texts: [TEXT, { ...TEXT, id: "t2", text: "Other" }] }, ["t1"]);
    type(words(), "Half a wor", false);
    open({ texts: [TEXT, { ...TEXT, id: "t2", text: "Other" }] }, ["t2"]);
    expect(ops).toEqual([{ op: "update_text", id: "t1", text: "Half a wor" }]);
    expect(words().value).toBe("Other");
  });

  it("drop an empty second line", () => {
    open({ texts: [{ ...TEXT, sub: "Lead" }] }, ["t1"]);
    type(named("Second line")!, "");
    expect(ops).toEqual([{ op: "update_text", id: "t1", sub: null }]);
  });

  it("belong to one text at a time", () => {
    open({ texts: [TEXT, { ...TEXT, id: "t2" }] }, ["t1", "t2"]);
    expect(named("Words")).toBeNull();
  });
});

describe("the look of a text", () => {
  it("picks a style and a way to appear", () => {
    open({ texts: [TEXT] }, ["t1"]);
    expect([lit("Style"), lit("Appears with")]).toEqual([["Clean"], ["Slide"]]);
    choose("Style", "Plate");
    choose("Appears with", "Pop");
    expect(ops).toEqual([
      { op: "update_text", id: "t1", style: "plate" },
      { op: "update_text", id: "t1", anim_in: "pop" },
    ]);
  });

  it("puts it in one of nine places, and nudges it from there", () => {
    open({ texts: [TEXT] }, ["t1"]);
    expect(lit("Place")).toEqual(["Middle"]);
    choose("Place", "Bottom left");
    key("Move down", "End");
    expect(ops).toEqual([
      { op: "update_text", id: "t1", pos: "bottom_left" },
      { op: "update_text", id: "t1", offset: [0, 0.5] },
    ]);
  });

  it("gives both ends one curve", () => {
    open({ texts: [TEXT] }, ["t1"]);
    fromPicker("Motion preset", "Bouncy");
    expect(ops).toMatchObject([{ op: "update_text", id: "t1", easing: "spring(140,7,1)" }]);
  });

  it("picks how it leaves", () => {
    open({ texts: [TEXT] }, ["t1"]);
    fromPicker("Leaves with", "Leaves with pop");
    expect(ops).toEqual([{ op: "update_text", id: "t1", anim_out: "pop" }]);
  });
});

it("turns one text into the new kind, and leaves several alone", async () => {
  const doc = docWith({ texts: [TEXT] });
  const made: EditOp[] = [];
  const edits = editsFor(doc, { apply: async (op) => (made.push(op), doc) });
  open({ texts: [TEXT] }, ["t1"], { edits });
  await act(async () => button("Turn into the new text")!.click());
  expect(made).toEqual([{ op: "text_to_free", id: "t1" }]);
  open({ texts: [TEXT, { ...TEXT, id: "t2" }] }, ["t1", "t2"]);
  expect(button("Turn into the new text")).toBeUndefined();
});
