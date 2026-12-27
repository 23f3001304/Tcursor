import { describe, expect, it } from "vitest";
import { entryOf, mixOf } from "../../../shared/looks/catalog";
import { TEXTS } from "../../../shared/words/recipes";
import { madeOf, READY, readyOf } from "../../../shared/made/recipes";
import {
  boxAround,
  EVERY_LOOK,
  keptThing,
  lookThing,
  LOOK_THINGS,
  MIX_THINGS,
  mixMs,
  READY_THINGS,
  TEXT_THINGS,
  wantsWords,
} from "./lookThings";
import { addOp, keyOf, thingOf } from "./things";

describe("effects as things to add", () => {
  it("keeps a new box inside the picture", () => {
    expect(boxAround([0.5, 0.5])).toEqual([0.38, 0.42, 0.24, 0.16]);
    expect(boxAround([0, 1]).slice(0, 2)).toEqual([0, 0.84]);
    expect(boxAround([0.5, 0.5], 0.5).slice(2)).toEqual([0.12, 0.08]);
  });

  it("carries the name, the group and the natural length", () => {
    const e = entryOf("tilt")!;
    expect(lookThing(e)).toMatchObject({ id: "look", name: "Tilt", hint: "Depth", len: e.secs * 1000 });
  });

  it("gives each its own key", () => {
    const keys = EVERY_LOOK.map(keyOf);
    expect(new Set(keys).size).toBe(keys.length);
    expect(keyOf(thingOf("blur"))).toBe("blur");
  });

  it("has every ready text, with its own length, and none that is empty", () => {
    expect(TEXT_THINGS.map((t) => t.like)).toEqual(TEXTS.map((t) => t.key));
    expect(TEXT_THINGS[0]).toMatchObject({ look: "free-text", len: TEXTS[0].secs * 1000 });
    expect(LOOK_THINGS.some((t) => t.look === "free-text")).toBe(false);
  });

  it("has every ready-made one, on the place it works on and with its own length", () => {
    expect(READY_THINGS.map((t) => t.name)).toEqual(READY.map((r) => r.name));
    const of = (key: string) => READY_THINGS.find((t) => t.made!.id === key)!;
    expect(of("dive")).toMatchObject({
      look: "made-cut",
      hint: "Changes",
      len: readyOf("dive")!.secs * 1000,
    });
    expect([of("wet-ink").look, wantsWords(of("wet-ink")), wantsWords(of("dive"))]).toEqual([
      "free-text",
      true,
      false,
    ]);
    expect(LOOK_THINGS.some((t) => t.look!.startsWith("made-"))).toBe(false);
  });

  it("brings a kept one back whole, with words when it needs some and has none", () => {
    const made = { ...madeOf(readyOf("wet-ink")!), like: undefined };
    const own = keptThing({ id: "oe1", name: "Mine", secs: 2, made });
    expect(own).toMatchObject({ look: "free-text", name: "Mine", hint: "Yours", len: 2000 });
    expect(addOp(own, { s: 0, e: 2000, row: 0 })).toMatchObject({
      op: "add_look",
      look: "free-text",
      words: { like: "rise" },
      made: { parts: made.parts },
    });
    const dive = keptThing({
      id: "oe2",
      name: "Deep",
      secs: 1,
      made: { ...madeOf(readyOf("dive")!), name: "Deep" },
    });
    expect(addOp(dive, { s: 0, e: 1000, row: 0 })).not.toHaveProperty("words");
  });

  it("lets a mix last as long as its longest part, and a change-over not count", () => {
    const longest = Math.max(...mixOf("golden")!.parts.map((q) => entryOf(q.look)!.secs * 1000));
    expect(mixMs(mixOf("golden")!)).toBe(longest);
    expect(mixMs(mixOf("theatre")!)).toBe(entryOf("two-lights")!.secs * 1000);
  });

  it("knows which ones want words", () => {
    const want = (key: string) => wantsWords(lookThing(entryOf(key)!));
    expect([want("word-by-word"), want("tilt"), wantsWords(thingOf("text"))]).toEqual([true, false, true]);
    expect(TEXT_THINGS.every(wantsWords)).toBe(true);
  });

  it("makes the right change", () => {
    const spot = { s: 1000.4, e: 5000, row: 2 };
    const rect = boxAround([0.5, 0.5]);
    expect(addOp(lookThing(entryOf("circle")!, rect), spot)).toEqual({
      op: "add_look",
      look: "circle",
      start_ms: 1000,
      end_ms: 5000,
      layer: 2,
      rect,
    });
    expect(addOp(MIX_THINGS[0], spot)).toEqual({
      op: "add_mix",
      mix: "golden",
      start_ms: 1000,
      end_ms: 5000,
    });
  });
});
