import { describe, expect, it } from "vitest";
import type { Caption, EditDoc, Speed, TextItem, Zoom } from "../../../shared/edit";
import { DOC } from "../../shell/shellFixture";
import { changeWords } from "./changeWords";
import { findSettings } from "./find";
import { wholeWords } from "./wholeWords";

const zoom = (id: string, s: number, scale = 2): Zoom => ({
  ...DOC.zooms[0],
  id,
  start_ms: s,
  end_ms: s + 2000,
  scale,
});
const doc = {
  ...DOC,
  zooms: [zoom("a", 0), zoom("b", 5000), zoom("c", 12_000)],
  texts: [
    { id: "t", kind: "title", start_ms: 1000, end_ms: 3000, size: "m", layer: 0, text: "Hi" } as TextItem,
  ],
  captions: [{ id: "k", start_ms: 0, end_ms: 900, text: "helo", words: [] } as unknown as Caption],
  speed: [{ id: "s", start_ms: 0, end_ms: 900, factor: 2 } as Speed],
  effects: [
    { id: "x", kind: "blur", start_ms: 0, end_ms: 4000, layer: 0, strength: 0.02 },
    { id: "y", kind: "blur", start_ms: 9000, end_ms: 9900, layer: 0, strength: 0.02 },
  ],
} as unknown as EditDoc;
const ask = (text: string, ...picks: string[]) => changeWords(text, doc, picks, { dur: 20_000, dim: 0.5 });

describe("changeWords", () => {
  it("moves the main value of what is picked", () => {
    expect(ask("closer", "a")).toMatchObject({
      op: { op: "update_zoom", id: "a", scale: 2.2 },
      did: "Zoom made closer",
    });
    expect(ask("Make it bigger, please", "t")).toMatchObject({
      op: { op: "update_text", id: "t", size: "l" },
    });
    expect(ask("slower", "s")).toMatchObject({ op: { op: "update_speed", id: "s", factor: 1.5 } });
  });
  it("reads slow and fast as movement on a zoom, and an exact amount", () => {
    expect(ask("slower and 1.5x", "a")?.op).toMatchObject({
      op: "batch",
      ops: [
        { op: "update_zoom", id: "a", zoom_in_ms: 900 },
        { op: "update_zoom", id: "a", scale: 1.5 },
      ],
    });
  });
  it("reaches every one of the same kind when asked", () => {
    const got = ask("make every zoom calmer", "a");
    expect(got?.op).toMatchObject({ op: "batch", ops: [{ id: "a" }, { id: "b" }, { id: "c" }] });
    expect(got?.did).toBe("3 zooms made calmer");
  });
  it("says what several of them now do", () => {
    expect(ask("follow the cursor", "a")?.did).toBe("Zoom now follows the cursor");
    expect(ask("make every zoom follow the cursor", "a")?.did).toBe("3 zooms now follow the cursor");
  });
  it("makes room for something that lasts the whole video", () => {
    const op = ask("keep it for the whole video", "x")?.op;
    expect(op).toEqual({ op: "update_effect", id: "x", start_ms: 0, end_ms: 20_000, layer: 2 });
  });
  it("never runs into a neighbour when it gets longer", () => {
    const near = { ...doc, zooms: [zoom("a", 0), zoom("b", 2400)] };
    expect(changeWords("longer", near, ["a"], { dur: 20_000, dim: 0.5 })?.op).toMatchObject({ end_ms: 2400 });
  });
  it("rewrites the words of one text or caption", () => {
    expect(ask("change it to “Hello there”", "k")?.op).toEqual({
      op: "update_caption",
      id: "k",
      text: "Hello there",
    });
    expect(ask("say Welcome", "t")?.op).toEqual({ op: "update_text", id: "t", text: "Welcome" });
  });
  it("leaves anything it does not fully understand to the AI", () => {
    for (const q of [
      "closer on the save button",
      "add a title that says closer",
      "2 seconds later",
      "make it red",
    ])
      expect(ask(q, "a")).toBeNull();
    expect(ask("closer")).toBeNull();
    expect(ask("closer", "a", "t")).toBeNull();
  });
});

describe("wholeWords", () => {
  it.each([
    ["Tidy up this recording", "tidy"],
    ["Zoom in where I click", "zoomClicks"],
    ["cut the quiet parts", "cutQuiet"],
    ["please remove all silences", "cutQuiet"],
    ["Write captions", "captions"],
  ])("%s", (text, job) => expect(wholeWords(text)).toBe(job));
  it.each([
    "cut the first pause",
    "zoom in on the second click",
    "clean up the title",
    "captions at the top",
  ])("%s goes to the AI", (text) => expect(wholeWords(text)).toBeNull());
});

describe("findSettings", () => {
  it("puts a setting whose name matches first, and hides the camera without a webcam", () => {
    expect(findSettings("blur", false)[0]).toMatchObject({ name: "Blur", section: "background" });
    expect(findSettings("webcam", false)).toEqual([]);
    expect(findSettings("mouse size", true)[0]).toMatchObject({ section: "cursor", name: "Size" });
  });
});
