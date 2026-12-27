import { beforeEach, describe, expect, it, vi } from "vitest";
import { stored } from "../../../../shared/art/art.fixture";
import { GRAPHICS, STYLES } from "../../../../shared/art/ready";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import type { Asset } from "../../../../shared/ipc/graphics";
import { look } from "../../../../shared/looks/look.fixture";
import { loadAssets } from "../../../hooks/assets/assets";
import { isRow, type MenuItem, type MenuRow } from "../../../menu/types";
import { DOC, editsFor, NO_PICKS, shellProps } from "../../../shell/shellFixture";
import { pictureMenu } from "../../../stage/pick/pictureMenu";
import { blocksOf } from "../../model/blocks";
import { DARK, toneFor } from "../../paint/tones";
import { clipMenu } from "../clipMenu";
import { placeMenu } from "../placeMenu";
import { withPicks } from "../withPicks";
import { addGraphic } from "./addGraphic";

let ops: EditOp[];
let mine: Asset[] = [];
vi.mock("../../../../shared/ipc/graphics", async (all) => ({
  ...(await all<object>()),
  assetList: async () => mine,
}));
const asset = (id: string, name: string) => ({ id, name, kind: "picture", thumb: null }) as Asset;

const DUR = 20_000;
const openSection = vi.fn();
const onSeek = vi.fn();
const focusWords = vi.fn();
const bars = look("g", "graphic", 1000, 6000, { art: stored("bars") });

function props(over: Partial<EditDoc> = {}, ids: string[] = []) {
  const doc = { ...DOC, zooms: [], ...over } as EditDoc;
  const apply = async (op: EditOp) => (ops.push(op), doc);
  const edits = editsFor(doc, { apply, doc: () => doc, dur: () => DUR, picks: () => ids });
  const p = shellProps({ doc, edits, dur: DUR, onSeek, focusWords, picks: { ...NO_PICKS, openSection } });
  return ids.length ? withPicks(p, ids) : p;
}
const rowOf = (items: readonly MenuItem[], label: string): MenuRow =>
  items.filter(isRow).find((r) => r.label === label)!;
const names = (items: readonly MenuItem[] = []) => items.filter(isRow).map((r) => r.label);
const done = () => new Promise((r) => setTimeout(r));

beforeEach(async () => {
  [ops, mine] = [[], []];
  [openSection, onSeek, focusWords].forEach((f) => f.mockClear());
  await loadAssets();
});

describe("Add a graphic", () => {
  it("shows a few, and finds every other one by its name", () => {
    const row = addGraphic(props(), 4000);
    expect(names(row.sub).length).toBeLessThan(10);
    const all = names([...row.sub!, ...row.rest!]);
    expect(all).toEqual(expect.arrayContaining(GRAPHICS.map((g) => g.name)));
  });

  it("begins with what the user brought", async () => {
    mine = ["a", "b", "c", "d", "e"].map((id) => asset(id, `Thing ${id}`));
    await loadAssets();
    const row = addGraphic(props(), 4000);
    expect(names(row.sub).slice(0, 5)).toEqual(["Thing a", "Thing b", "Thing c", "Thing d", "Big number"]);
    expect(names(row.rest)[0]).toBe("Thing e");
    void rowOf(row.sub!, "Thing b").run!();
    await done();
    expect(ops[0]).toMatchObject({ op: "add_look", look: "graphic", start_ms: 4000, art: { like: "b" } });
    expect(focusWords).not.toHaveBeenCalled();
  });

  it("opens the whole page at that moment", () => {
    rowOf(addGraphic(props(), 4000).sub!, "All graphics…").run!();
    expect(onSeek).toHaveBeenCalledWith(4000);
    expect(openSection).toHaveBeenCalledWith("graphics");
  });

  it("is on the effects track, the film and the picture", () => {
    for (const track of ["effect", "film"] as const)
      expect(names(placeMenu(props(), track, 4000, { x: 0, y: 0 }).items)).toContain("Add a graphic");
    const hit = { id: null, camera: false, frac: [0.5, 0.5] as [number, number] };
    const menu = pictureMenu(props(), { hit, aim: null } as never, { x: 0, y: 0 });
    expect(names(menu.items)).toContain("Add a graphic");
  });
});

describe("the block of a graphic", () => {
  const items = () => clipMenu(props({ looks: [bars] }, ["g"]), 3000).items;

  it("is called what it shows, and has a colour of its own", () => {
    const block = blocksOf({ ...DOC, zooms: [], looks: [bars] }, DUR).find((b) => b.id === "g")!;
    expect(block).toMatchObject({ label: "Bars", mark: "graphics", kind: "look" });
    expect(toneFor(DARK, "look", block.mark)).toBe(DARK.block.graphic);
    expect(toneFor(DARK, "look", "effects")).toBe(DARK.block.look);
  });

  it("changes its style and its kind with a right click", async () => {
    const [, , poster] = STYLES;
    void rowOf(rowOf(items(), "Style").sub!, poster.name).run!();
    void rowOf(rowOf(items(), "Swap for…").sub!, "Columns").run!();
    await done();
    expect(ops).toMatchObject([
      { op: "update_look", id: "g", art: { style: poster.key } },
      { op: "update_look", id: "g", art: { like: "columns" } },
    ]);
    expect(rowOf(rowOf(items(), "Swap for…").sub!, "Bars").on).toBe(true);
  });

  it("goes to its words, and has no such row without any", () => {
    rowOf(items(), "Edit the words").run!();
    expect(focusWords).toHaveBeenCalled();
    const bare = { ...bars, art: stored("ring-around") };
    expect(names(clipMenu(props({ looks: [bare] }, ["g"]), 3000).items)).not.toContain("Edit the words");
  });
});
