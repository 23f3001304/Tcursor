import { beforeEach, describe, expect, it } from "vitest";
import type { EditDoc } from "../../../../shared/edit";
import { LOOKS } from "../../../../shared/looks/catalog";
import { look } from "../../../../shared/looks/look.fixture";
import { madeOf, READY, readyOf } from "../../../../shared/made/recipes";
import { searchMenu, type MenuRow } from "../../../menu/types";
import { clipMenu } from "../clipMenu";
import { placeMenu } from "../placeMenu";
import {
  DUR,
  clip,
  done,
  forget,
  names,
  onSeek,
  openSection,
  ops,
  pick,
  props,
  rowOf,
} from "./effectsFixture";

beforeEach(forget);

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
    ops.length = 0;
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
