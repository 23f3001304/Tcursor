import { beforeEach, describe, expect, it } from "vitest";
import { GRAPHIC } from "../../../../shared/art/ready";
import { LOOKS } from "../../../../shared/looks/catalog";
import { look } from "../../../../shared/looks/look.fixture";
import { madeOf, READY, readyOf } from "../../../../shared/made/recipes";
import { MOTIONS, STYLES } from "../../../../shared/words/recipes";
import { searchMenu } from "../../../menu/types";
import { pictureMenu } from "../../../stage/pick/pictureMenu";
import { clipMenu } from "../clipMenu";
import { placeMenu } from "../placeMenu";
import { addEffect } from "./addEffect";
import { done, forget, names, onSeek, openSection, ops, props, rowOf } from "./effectsFixture";

beforeEach(forget);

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
