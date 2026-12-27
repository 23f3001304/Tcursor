import { describe, expect, it } from "vitest";
import { look } from "../../../shared/looks/look.fixture";
import { madeOf, readyOf } from "../../../shared/made/recipes";
import { readyThing } from "../../timeline/model/lookThings";
import { stored } from "../../../shared/art/art.fixture";
import { graphicOf } from "../../../shared/art/ready";
import type { Graphic } from "../../model/graphic";
import { madeOps, resetOps, swapGraphicOps, swapMadeOps } from "./lookOps";

const DUR = 20_000;
const thing = (key: string) => readyThing(readyOf(key)!);
const made = (key: string) => ({ ...madeOf(readyOf(key)!), like: key });
const secs = (key: string) => readyOf(key)!.secs * 1000;
const film = look("k", "made-picture", 1000, 1000 + secs("film-look"), {
  made: made("film-look"),
  set: { halo: 1 },
});

describe("another effect in place of one that was made", () => {
  it("takes its place, its length and none of the old settings", () => {
    expect(swapMadeOps(film, thing("one-bit"), DUR)).toEqual([
      { op: "update_look", id: "k", made: { like: "one-bit" }, set: { halo: null } },
      { op: "update_look", id: "k", end_ms: 1000 + secs("one-bit") },
    ]);
  });

  it("keeps a length somebody set, and moves to the place the new one works on", () => {
    const own = { ...film, end_ms: 2345 };
    expect(swapMadeOps(own, thing("paper-stage"), DUR)).toMatchObject([
      { look: thing("paper-stage").look, made: { like: "paper-stage" } },
    ]);
  });

  it("stays a text on a text", () => {
    const text = look("k", "free-text", 0, 4000, { words: { text: "Hello" } });
    expect(swapMadeOps(text, thing("wet-ink"), DUR)).toEqual([
      { op: "update_look", id: "k", made: { like: "wet-ink" }, set: {} },
    ]);
  });
});

describe("another graphic in place of one", () => {
  const ms = (key: string) => graphicOf(key)!.secs * 1000;
  const bars = look("g", "graphic", 1000, 1000 + ms("bars"), { art: stored("bars") }) as Graphic;
  const [style] = [bars.art.style];

  it("is as long as the new one needs, unless somebody set a length", () => {
    const at = { op: "update_look", id: "g", art: { like: "donut", style } };
    expect(swapGraphicOps(bars, "donut", DUR)).toEqual([{ ...at, end_ms: 1000 + ms("donut") }]);
    expect(swapGraphicOps({ ...bars, end_ms: 2345 }, "donut", DUR)).toEqual([at]);
    expect(swapGraphicOps({ ...bars, whole: true }, "donut", DUR)).toEqual([at]);
  });

  it("is nothing to do when it is the same one", () => {
    expect(swapGraphicOps(bars, "bars", DUR)).toEqual([]);
  });

  it("goes back to how it came, in the style it has, and to its place", () => {
    const moved = { ...bars, stand: { at: [0.2, 0] as [number, number] } };
    expect(resetOps(moved)).toEqual([
      { op: "update_look", id: "g", art: { like: "bars", style }, stand: null },
    ]);
    const drawn = { ...moved, art: { ...moved.art, like: undefined } };
    expect(resetOps(drawn)).toEqual([{ op: "update_look", id: "g", stand: null }]);
  });
});

describe("beginning again", () => {
  it("forgets which one it was first, or naming it once more would change nothing", () => {
    expect(madeOps(film, { like: "film-look" })).toEqual([
      { op: "update_look", id: "k", made: { like: null } },
      { op: "update_look", id: "k", made: { like: "film-look" }, set: { halo: null } },
    ]);
  });

  it("goes back to the ready-made one, or only puts the sliders back when there is none", () => {
    expect(resetOps(film)[2]).toMatchObject({ strength: 0.6, set: { halo: null } });
    expect(resetOps(film)).toHaveLength(3);
    const own = { ...film, made: { ...film.made!, like: undefined } };
    expect(resetOps(own)).toEqual([{ op: "update_look", id: "k", strength: 0.6, set: { halo: null } }]);
  });
});
