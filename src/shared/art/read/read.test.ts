import { describe, expect, it } from "vitest";
import { stored } from "../art.fixture";
import { GRAPHICS } from "../ready";
import type { Art, Part } from "../types";
import { movesItself, partName, partOf, placedParts, plainName, plainSum, restOf } from "./parts";
import { actOf, hasDepth, usualDepth } from "./solids";
import { cellOf, moved, newRow, renamed, tableChange, tablesOf, withCell } from "./tables";
import { fillTone, hasOwnTones, hexOf, ownTones, plainTones, styleOf } from "./tones";
import { fromTable, hasNumber, ownWords, readText, writeText } from "./words";

const drawing = (parts: Part[], over: Partial<Art> = {}): Art => ({
  say: "",
  size: [1600, 900],
  parts,
  ...over,
});

describe("the parts of a graphic", () => {
  it("are found in every group, with the table that makes their copies", () => {
    const all = placedParts([
      { id: "a", kind: "box" },
      { id: "g", kind: "group", many: { data: "rows" }, parts: [{ id: "b", kind: "words" }] },
    ]);
    expect(all.map(({ part, depth, of }) => [part.id, depth, of])).toEqual([
      ["a", 0, null],
      ["g", 0, "rows"],
      ["b", 1, "rows"],
    ]);
    const art = stored("quote", {
      parts: [{ id: "g", kind: "group", parts: [{ id: "card", kind: "box" }] }],
    });
    expect(partOf(art, "card")?.kind).toBe("box");
  });

  it("have names that a person can read", () => {
    expect(["n1-name", "words2", "sub"].map(plainName)).toEqual(["N1 name", "Words 2", "Line below"]);
    expect(partName({ kind: "oval" })).toBe("Circle");
  });

  it("say which of their numbers move by themselves", () => {
    expect([undefined, 4, "grow*2", [[0, 1] as [number, number]]].map(movesItself)).toEqual([
      false,
      false,
      true,
      true,
    ]);
  });

  it("know where such a number rests, as a place to begin", () => {
    expect(restOf("(1600-40*(n-1))/n", 0, 3)).toBe(506.67);
    expect(
      restOf(
        [
          [0, 5],
          [1, 80, "out"],
        ],
        0,
      ),
    ).toBe(80);
    expect(restOf("sin(t)*4", 7)).toBe(7);
    expect(restOf(undefined, 1)).toBe(1);
    expect(plainSum("2+", 1)).toBeNull();
  });
});

describe("the words of a graphic", () => {
  it("show the number that is counted to, and keep where it began", () => {
    const said = readText("{0>12.5}x");
    expect(said).toEqual({ shown: "12.5x", from: "0" });
    expect(writeText({ ...said, shown: "about 1,400 files" })).toBe("about {0>1,400} files");
    expect(writeText({ ...said, shown: "none" })).toBe("none");
    expect(hasNumber("four")).toBe(false);
  });

  it("are only those that are written in the drawing itself", () => {
    expect(fromTable("{name}")).toBe(true);
    expect(fromTable("{0>40}%")).toBe(false);
    expect(ownWords(stored("timeline")).map((p) => p.id)).toEqual(["title"]);
    expect(ownWords(stored("bars")).map((p) => p.id)).toEqual(["title", "source"]);
  });
});

describe("the tables of a graphic", () => {
  it("say what each row has", () => {
    const [toggles] = tablesOf(stored("toggles"));
    expect(toggles).toMatchObject({ columns: [], notes: true, icons: true, chart: null });
    const [bars] = tablesOf(stored("bars"));
    expect(bars).toMatchObject({ name: "Table", columns: [""], icons: false });
    expect(bars.chart).toMatchObject({ id: "chart", focus: ["Asia, Everest"], after: " m", named: false });
    expect(tablesOf(stored("heat"))[0].columns).toHaveLength(12);
  });

  it("can all be read, for every ready-made graphic", () => {
    for (const g of GRAPHICS) {
      const art = stored(g.key);
      const shown = tablesOf(art).map((t) => t.key);
      const has = Object.entries(art.data ?? {}).filter(([, rows]) => rows.some((r) => r.name));
      expect([g.key, ...shown]).toEqual(expect.arrayContaining(has.map(([k]) => k)));
    }
  });

  it("take a new value in any column", () => {
    const row = { name: "May", value: 1 };
    expect(withCell(row, 0, 5)).toEqual({ name: "May", value: 5 });
    const wide = withCell(row, 2, 9);
    expect(wide).toEqual({ name: "May", value: 1, more: [0, 9] });
    expect([0, 1, 2, 3].map((i) => cellOf(wide, i))).toEqual([1, 0, 9, 0]);
  });

  it("move a row, and begin a new one with as many values as the others", () => {
    expect(moved(["a", "b", "c"], 0, 1)).toEqual(["b", "a", "c"]);
    const [heat] = tablesOf(stored("heat"));
    expect(newRow(heat)).toMatchObject({ name: "New 8", more: expect.any(Array) });
    expect(newRow(heat).more).toHaveLength(11);
  });

  it("keep a row held up under its new name", () => {
    const [bars] = tablesOf(stored("bars"));
    expect(renamed(bars, bars.rows, 0, "Cutting")).toMatchObject({
      data: { rows: [{ name: "Cutting" }, {}, {}, {}, {}, {}] },
      parts: { chart: { chart: { focus: ["Cutting"] } } },
    });
    expect(renamed(bars, bars.rows, 1, "Taking").parts).toBeUndefined();
    expect(tableChange(bars, null, { after: "%" })).toEqual({ parts: { chart: { chart: { after: "%" } } } });
  });
});

describe("the colours of a graphic", () => {
  const { tones } = styleOf(undefined);

  it("come from its style until it has one of its own", () => {
    expect(hexOf({ style: undefined }, "accent")).toBe(tones.accent.toLowerCase());
    expect(hexOf({ tones: { accent: "#0f0" } }, "accent/0.4")).toBe("#00ff00");
    expect(hexOf({}, "nobody")).toBeNull();
    expect(fillTone({ tones: ["accent", "ground"] })).toBe("accent");
  });

  it("go back to the style without losing the names that only this drawing knows", () => {
    const art = drawing([], { font: "poster", tones: { accent: "#123456", skin: "#ffaa88" } });
    expect(ownTones(art)).toEqual([{ key: "skin", label: "Skin" }]);
    expect(plainTones(art)).toEqual({ font: null, tones: { accent: null } });
    expect([art, drawing([], { tones: { skin: "#ffaa88" } })].map(hasOwnTones)).toEqual([true, false]);
  });
});

describe("the things with depth", () => {
  it("are known by the stage they stand in, however deep in a group", () => {
    const solid = placedParts(stored("solid-word").parts).map(({ part, solid }) => [part.id, solid]);
    expect(solid).toEqual([
      ["stage", false],
      ["word", true],
      ["sub", false],
    ]);
  });

  it("are as deep as the engine makes them when nothing is said", () => {
    expect(usualDepth({ kind: "words", size: 100 }, 1)).toBe(22);
    expect(usualDepth({ kind: "box", w: 140, h: 40 }, 1)).toBe(40);
    expect(usualDepth({ kind: "picture", w: 1000 }, 1)).toBe(30);
    expect(hasDepth({ kind: "box", line: "ink" })).toBe(false);
    expect(hasDepth({ kind: "box", line: "ink", fill: "card" })).toBe(true);
  });

  it("find a movement by a piece of its name, as the engine does", () => {
    expect(actOf("walk", ["Idle", "Armature|Walk"])).toBe("Armature|Walk");
    expect([actOf("", ["Idle"]), actOf("swim", ["Idle"])]).toEqual(["", ""]);
  });
});
