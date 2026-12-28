import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import { GRAPHIC } from "../../../../shared/art/ready";
import { LOOKS } from "../../../../shared/looks/catalog";
import { look } from "../../../../shared/looks/look.fixture";
import { madeOf, READY, readyOf } from "../../../../shared/made/recipes";
import { MOTIONS, STYLES } from "../../../../shared/words/recipes";
import { isRow, searchMenu, type MenuItem, type MenuRow } from "../../../menu/types";
import { DOC, editsFor, NO_PICKS, shellProps } from "../../../shell/shellFixture";
import type { ShellProps } from "../../../shell/shellProps";
import { pictureMenu } from "../../../stage/pick/pictureMenu";
import { clipMenu } from "../clipMenu";
import { placeMenu } from "../placeMenu";
import { withPicks } from "../withPicks";
import { addEffect } from "./addEffect";

const DUR = 20_000;
let ops: EditOp[];
const openSection = vi.fn();
const onSeek = vi.fn();
const pick = vi.fn();
const clip = (id: string, a: number, b: number) => ({ id, src_in_ms: a, src_out_ms: b, transition_in_ms: 0 });

function props(over: Partial<EditDoc> = {}, ids: string[] = []): ShellProps {
  const doc = { ...DOC, zooms: [], ...over } as EditDoc;
  const edits = editsFor(doc, {
    apply: async (op) => {
      ops.push(op);
      return doc;
    },
    dur: () => DUR,
    picks: () => ids,
  });
  const p = shellProps({ doc, edits, dur: DUR, onSeek, picks: { ...NO_PICKS, openSection, pick } });
  return ids.length ? withPicks(p, ids) : p;
}
const rowOf = (items: readonly MenuItem[], label: string): MenuRow =>
  items.filter(isRow).find((r) => r.label === label)!;
const names = (items: readonly MenuItem[] = []) => items.filter(isRow).map((r) => r.label);
const done = () => new Promise((r) => setTimeout(r));

beforeEach(() => {
  ops = [];
  [openSection, onSeek, pick].forEach((f) => f.mockClear());
});

describe("Add an effect", () => {
  it("shows a few, and finds every other one by its name", () => {
    const row = addEffect(props(), 4000);
    expect(names(row.sub).length).toBeLessThan(10);
    const all = names([...row.sub!, ...row.rest!]);
    const looks = LOOKS.filter((e) => e.group !== "own" && e.key !== GRAPHIC);
    expect(all).toEqual(expect.arrayContaining([...looks, ...READY].map((e) => e.name)));
    const plain = LOOKS.filter((e) => e.group === "own").map((e) => e.name);
    expect(plain.filter((name) => all.includes(name))).toEqual([]);
    expect(names(searchMenu([row], "page turn"))).toEqual(["Add an effect: page turn"]);
  });

  it("adds at the place that was pressed", async () => {
    void rowOf(addEffect(props(), 4000).sub!, "Tilt").run!();
    await done();
    expect(ops[0]).toMatchObject({ op: "add_look", look: "tilt", start_ms: 4000 });
  });

  it("opens the whole page at that moment", () => {
    rowOf(addEffect(props(), 4000).sub!, "All effects…").run!();
    expect(onSeek).toHaveBeenCalledWith(4000);
    expect(openSection).toHaveBeenCalledWith("effects");
  });

  it("is on the effects track, the film and the picture", async () => {
    for (const track of ["effect", "film"] as const)
      expect(names(placeMenu(props(), track, 4000, { x: 0, y: 0 }).items)).toContain("Add an effect");
    const hit = { id: null, camera: false, frac: [0.5, 0.5] as [number, number] };
    const menu = pictureMenu(props(), { hit, aim: null } as never, { x: 0, y: 0 });
    void rowOf(rowOf(menu.items, "Add an effect").sub!, "Circle").run!();
    await done();
    expect(ops[0]).toMatchObject({ look: "circle", rect: [0.38, 0.42, 0.24, 0.16] });
  });
});

describe("Change over with", () => {
  const clips = [clip("a", 0, 8000), clip("b", 8000, DUR)];
  const film = (over: Partial<EditDoc>, t: number) =>
    rowOf(placeMenu(props(over), "film", t, { x: 0, y: 0 }).items, "Change over with…");

  it("is only offered near a join", () => {
    expect(film({ clips }, 8900)).toBeDefined();
    expect(film({ clips }, 12_000)).toBeUndefined();
    expect(film({}, 8000)).toBeUndefined();
  });

  const every = (r: MenuRow) => names([...r.sub!, ...r.rest!]);

  it("shows a few change-overs, knows them all and puts one right on the join", async () => {
    const row = film({ clips }, 8900);
    const [old, ready] = [LOOKS.filter((e) => e.place === "cut" && e.group !== "own"), READY];
    const changes = ready.filter((r) => r.made.on === "cut").map((r) => r.name);
    expect(names(row.sub).length).toBeLessThan(14);
    expect(every(row).sort()).toEqual(
      ["Nothing", "All change-overs…", ...changes, ...old.map((e) => e.name)].sort(),
    );
    expect(names(searchMenu([row], "honeycomb"))).toEqual(["Change over with…: honeycomb"]);
    expect(rowOf(row.sub!, "Nothing").on).toBe(true);
    rowOf(row.sub!, "Page turn").run!();
    await done();
    expect(ops[0]).toMatchObject({ op: "add_look", look: "page-turn", start_ms: 8000 });
  });

  it("puts a ready-made one of the studio there, also in place of another", async () => {
    rowOf(film({ clips }, 8900).sub!, "Dive").run!();
    await done();
    expect(ops[0]).toMatchObject({
      op: "add_look",
      look: "made-cut",
      start_ms: 8000,
      made: { like: "dive" },
    });
    ops = [];
    const made = madeOf(readyOf("dive")!);
    const had = film({ clips, looks: [look("k", "made-cut", 8000, 8900, { made })] }, 8000);
    expect([had.more, rowOf(had.sub!, "Dive").on]).toEqual(["Dive", true]);
    rowOf(film({ clips, looks: [look("k", "whip", 8000, 8700)] }, 8000).rest!, "Swing").run!();
    await done();
    expect(JSON.stringify(ops)).toContain('"look":"made-cut","made":{"like":"swing"}');
  });

  it("has the one that is there in sight, and opens the page with all of them", () => {
    const row = film({ clips, looks: [look("k", "honeycomb", 8000, 8700)] }, 8000);
    expect(rowOf(row.sub!, "Honeycomb").on).toBe(true);
    rowOf(row.sub!, "All change-overs…").run!();
    expect(onSeek).toHaveBeenCalledWith(8000);
    expect(openSection).toHaveBeenCalledWith("effects");
  });

  it("swaps the one that is there, or takes it out", async () => {
    const row = film({ clips, looks: [look("k", "whip", 8000, 8700)] }, 8000);
    expect(row.more).toBe("Whip");
    rowOf(row.sub!, "Page turn").run!();
    rowOf(row.sub!, "Nothing").run!();
    await done();
    expect(ops).toMatchObject([
      { op: "update_look", id: "k", look: "page-turn" },
      { op: "remove_look", id: "k" },
    ]);
    expect(pick).toHaveBeenCalledWith(["k"]);
  });

  it("is on a clip near its end, and on a part that was taken out", () => {
    expect(names(clipMenu(props({ clips }, ["b"]), 8200).items)).toContain("Change over with…");
    const cuts = [{ id: "c", start_ms: 4000, end_ms: 14_000 }];
    expect(names(clipMenu(props({ cuts }, ["c"]), 9000).items)).toContain("Change over with…");
  });
});

describe("the menu of an effect", () => {
  const menu = (key: string, over = {}) => {
    const p = props({ looks: [look("k", key, 1000, 5000, over)] }, ["k"]);
    return clipMenu(p, 9000);
  };

  it("has everything the page has, in short", () => {
    expect(names(menu("tilt").items)).toEqual([
      "Swap for…",
      "Strength",
      "Whole video",
      "Reset",
      "Duplicate",
      "Delete",
    ]);
    expect(menu("tilt").hint).toBe("Change this effect");
  });

  it("of a free text has its style and its motion", async () => {
    const shown = menu("free-text", { words: { text: "Hello", style: STYLES[0].key } });
    expect(shown.hint).toBe("Change this text");
    const own = names(shown.items).slice(0, 5);
    expect(own).toEqual(["Edit the words", "Style", "Motion", "Effect", "Whole video"]);
    expect(rowOf(shown.items, "Style").more).toBe(STYLES[0].name);
    rowOf(rowOf(shown.items, "Motion").sub!, MOTIONS[0].name).run!();
    await done();
    expect(ops).toMatchObject([{ op: "update_look", id: "k", words: { motion: MOTIONS[0].key } }]);
  });

  it("of a free text takes a ready-made effect of the studio, or none", async () => {
    const made = madeOf(readyOf("wet-ink")!);
    const { items } = menu("free-text", { words: { text: "Hello" }, made });
    const effect = rowOf(items, "Effect");
    expect([effect.more, rowOf(effect.sub!, "Wet ink").on, rowOf(effect.sub!, "None").on]).toEqual([
      "Wet ink",
      true,
      false,
    ]);
    rowOf(effect.sub!, "None").run!();
    await done();
    expect(ops).toEqual([{ op: "update_look", id: "k", made: null }]);
  });

  it("of an effect of your own says its name, and only has a strength when it uses one", async () => {
    const made = { ...madeOf(readyOf("one-bit")!), name: "Mine" };
    const own = menu("made-picture", { made });
    expect(own.title).toBe("Mine");
    expect(names(own.items)).toEqual(["Start from another", "Whole video", "Reset", "Duplicate", "Delete"]);
    const other = rowOf(rowOf(own.items, "Start from another").sub!, "Ink dots");
    expect(other.on).toBe(false);
    other.run!();
    await done();
    expect(JSON.stringify(ops)).toContain('"made":{"like":"ink-dots"}');
    const strong = { ...made, parts: [{ pixels: { gain: "1 + s" } }] };
    expect(names(menu("made-picture", { made: strong }).items)).toContain("Strength");
  });

  it("leaves out what an effect does not have", () => {
    expect(names(menu("page-turn").items)).not.toContain("Whole video");
    expect(names(menu("carousel").items)).not.toContain("Strength");
    expect(names(menu("word-by-word").items)[0]).toBe("Edit the words");
    expect(names(menu("circle", { whole: true }).items)).not.toContain("Duplicate");
  });

  it("swaps, resets and puts on for the whole video", async () => {
    const { items } = menu("tilt", { strength: 0.9 });
    rowOf(rowOf(items, "Swap for…").sub!, "Glass block").run!();
    rowOf(items, "Reset").run!();
    rowOf(items, "Whole video").run!();
    await done();
    expect(ops).toMatchObject([{ look: "glass-block" }, { strength: 0.6 }, { whole: true }]);
    expect(rowOf(menu("tilt").items, "Reset").off).toBe(true);
  });
});
