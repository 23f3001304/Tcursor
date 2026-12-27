import { describe, expect, it } from "vitest";
import type { EditDoc, Look } from "../../../shared/edit";
import { lookName } from "../../../shared/looks/catalog";
import { look } from "../../../shared/looks/look.fixture";
import { madeOf, readyOf } from "../../../shared/made/recipes";
import { pickedOf } from "../../model/selected";
import { DOC } from "../../shell/shellFixture";
import { mainValue } from "../quick/mainValue";
import { opsForChanges, removeOps } from "./blockOps";
import { blocksOf } from "./blocks";

const DUR = 20_000;
const doc = (looks: Look[], over: Partial<EditDoc> = {}): EditDoc => ({ ...DOC, zooms: [], looks, ...over });
const blocks = (d: EditDoc) => blocksOf(d, DUR).filter((b) => b.kind === "look" || b.kind === "fx");

describe("effects on the timeline", () => {
  it("are one block each on the effects track, with the icon of their group", () => {
    const [b] = blocks(doc([look("k", "tilt", 1000, 5000, { layer: 1 })]));
    expect(b).toMatchObject({
      id: "k",
      track: "effect",
      s: 1000,
      e: 5000,
      row: 1,
      label: "Tilt",
      mark: "depth",
    });
    expect(b.covered).toBeFalsy();
  });

  it("go by the name somebody gave them, and by what they are when there is none", () => {
    const made = { ...madeOf(readyOf("one-bit")!), name: "Old screen" };
    const label = (name: string) =>
      blocks(doc([look("k", "made-picture", 0, 5000, { made: { ...made, name } })]))[0].label;
    expect([label("Old screen"), label(" ")]).toEqual(["Old screen", lookName("made-picture")]);
  });

  it("share their rows with the older ones", () => {
    const old = { id: "x", kind: "blur", start_ms: 0, end_ms: 4000, layer: 0 };
    const d = doc([look("k", "tilt", 1000, 5000)], { effects: [old] as unknown as EditDoc["effects"] });
    const rows = blocks(d).map((b) => b.row);
    expect(new Set(rows).size).toBe(2);
  });

  it("leave out what is on for the whole video", () => {
    expect(blocks(doc([look("k", "sunlight", 0, 5000, { whole: true })]))).toEqual([]);
  });

  it("say which change-over covers them", () => {
    const d = doc([look("k", "burn", 1000, 5000), look("o", "melt", 500, 6000, { layer: 1 })]);
    const hints = Object.fromEntries(blocks(d).map((b) => [b.id, b.hint]));
    expect(hints).toEqual({ k: "Covered by Melt", o: "" });
    const part = doc([look("k", "burn", 1000, 5000), look("o", "melt", 3000, 6000, { layer: 1 })]);
    expect(blocks(part)[0].hint).toBe("Partly covered by Melt");
    const both = doc([look("k", "tilt", 1000, 5000), look("o", "cloth", 500, 6000, { layer: 1 })]);
    expect(blocks(both).some((b) => b.covered || b.hint)).toBe(false);
  });

  it("move, resize and change rows with one change", () => {
    const d = doc([look("k", "tilt", 1000, 5000)]);
    const [from] = blocks(d);
    const to = { ...from, s: 2000, e: 6000, row: 2 };
    expect(opsForChanges([{ from, to }], blocks(d), DUR)).toEqual([
      { op: "update_look", id: "k", start_ms: 2000, end_ms: 6000, layer: 2 },
    ]);
  });

  it("are removed by their own change, on the timeline or not", () => {
    const d = doc([look("k", "tilt", 1000, 5000), look("w", "glow", 0, 1000, { whole: true })]);
    expect(removeOps(d, ["k", "w"])).toMatchObject({
      op: "batch",
      ops: [
        { op: "remove_look", id: "k" },
        { op: "remove_look", id: "w" },
      ],
    });
  });

  it("put their strength on the quick bar, unless they have none", () => {
    const of = (key: string) => mainValue(pickedOf(doc([look("k", key, 0, 2000)]), ["k"])!.hits, 0.5);
    expect(of("tilt")).toMatchObject({
      name: "Strength",
      text: "60%",
      more: [{ op: "update_look", id: "k", strength: 0.7 }],
    });
    expect(of("carousel")).toBeNull();
  });

  it("carry the words of a free text, and put its size on the quick bar", () => {
    const words = { text: "Say *it*\nagain", face: { size: 0.2 }, steps: [{ secs: 0.5, spread: 0.5 }] };
    const d = doc([look("k", "free-text", 0, 4000, { words })]);
    expect(blocks(d)[0]).toMatchObject({ label: "Say it", rampIn: 1000, rampOut: 0 });
    expect(mainValue(pickedOf(d, ["k"])!.hits, 0.5)).toMatchObject({
      name: "Text size",
      text: "20%",
      more: [{ op: "update_look", id: "k", words: { face: { size: 0.23 } } }],
    });
    expect(blocks(doc([look("k", "free-text", 0, 4000, { words: { text: "" } })]))[0].label).toBe("Text");
  });
});
