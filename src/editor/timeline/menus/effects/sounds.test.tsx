import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import { SOUNDS, STYLES } from "../../../../shared/sound/catalog";
import { music, sound } from "../../../../shared/sound/sound.fixture";
import { askRows } from "../../../ask/box/rows";
import { isRow, type MenuItem, type MenuRow } from "../../../menu/types";
import { DOC, editsFor, NO_PICKS, shellProps } from "../../../shell/shellFixture";
import { blocksOf } from "../../model/blocks";
import { mainValue } from "../../quick/mainValue";
import { clipMenu } from "../clipMenu";
import { placeMenu } from "../placeMenu";
import { allMuted, setShown } from "../trackState";
import { withPicks } from "../withPicks";
import { addSound } from "./addSound";

let ops: EditOp[];
const openSection = vi.fn();
const DUR = 20_000;

function props(over: Partial<EditDoc> = {}, ids: string[] = []) {
  const doc = { ...DOC, zooms: [], trim: { in_ms: 0, out_ms: 0 }, ...over } as EditDoc;
  const apply = async (op: EditOp) => (ops.push(op), doc);
  const edits = editsFor(doc, { apply, doc: () => doc, dur: () => DUR, picks: () => ids });
  const p = shellProps({ doc, edits, dur: DUR, picks: { ...NO_PICKS, openSection } });
  return ids.length ? withPicks(p, ids) : p;
}
const rowOf = (items: readonly MenuItem[], label: string): MenuRow =>
  items.filter(isRow).find((r) => r.label === label)!;
const names = (items: readonly MenuItem[] = []) => items.filter(isRow).map((r) => r.label);
const done = () => new Promise((r) => setTimeout(r));

beforeEach(() => {
  ops = [];
  openSection.mockClear();
});

describe("Add a sound", () => {
  it("shows a few, finds every other one by its name, and leads to the page with all", () => {
    const row = addSound(props(), 4000);
    expect(names(row.sub).length).toBeLessThan(10);
    const all = names([...row.sub!, ...row.rest!]);
    expect(all).toEqual(expect.arrayContaining([...SOUNDS, ...STYLES].map((s) => s.name)));
    expect(new Set(all).size).toBe(all.length);
    rowOf(row.sub!, "All sounds and music…").run!();
    expect(openSection).toHaveBeenCalledWith("sound");
  });

  it("puts the strongest moment where it was asked for", async () => {
    rowOf(addSound(props(), 4000).sub!, "Whoosh").run!();
    await done();
    const whoosh = SOUNDS.find((s) => s.key === "whoosh")!;
    const start_ms = 4000 - Math.round(whoosh.secs * whoosh.hit * 1000);
    expect(ops[0]).toMatchObject({ op: "add_sound", kind: "whoosh", start_ms });
  });

  it("is offered on the empty places of the timeline, also on the tracks of the sounds", () => {
    for (const id of ["sound", "music", "mic"] as const)
      expect(names(placeMenu(props(), id, 1000, { x: 0, y: 0 }).items), id).toContain("Add a sound");
  });
});

describe("the menu of a sound", () => {
  const sounds = [sound("s", "whoosh", 1000, 1800), music("m", 0, 9000)];

  it("sets the volume and mutes", async () => {
    const p = props({ sounds }, ["s"]);
    const { items } = clipMenu(p, 1200);
    rowOf(rowOf(items, "Volume").sub!, "Quiet").run!();
    rowOf(items, "Mute").run!();
    await done();
    expect(ops).toEqual([
      { op: "update_sound", id: "s", gain: 0.5 },
      { op: "update_sound", id: "s", muted: true },
    ]);
  });

  it("changes the style of music, and keeps it on for the whole video", async () => {
    const { items } = clipMenu(props({ sounds }, ["m"]), 1200);
    rowOf(rowOf(items, "Style").sub!, STYLES[0].name).run!();
    rowOf(items, "Keep on for the whole video").run!();
    await done();
    expect(ops).toEqual([
      { op: "update_sound", id: "m", music: { style: STYLES[0].key } },
      { op: "update_sound", id: "m", whole: true },
    ]);
  });

  it("changes the volume in steps of a tenth, never below nothing", () => {
    const [quiet, silent] = [0.15, 0].map((gain) => sound("s", "whoosh", 0, 900, { gain }));
    const at = (s: typeof quiet) => mainValue([{ kind: "sound", sound: s }], 0.5)!;
    expect(at(quiet)).toMatchObject({
      name: "Volume",
      text: "15%",
      less: [{ op: "update_sound", id: "s", gain: 0.05 }],
      more: [{ op: "update_sound", id: "s", gain: 0.25 }],
    });
    expect(at(silent).less).toMatchObject([{ gain: 0 }]);
  });
});

it("a track of sounds is turned off by muting all that lies on it", async () => {
  const sounds = [sound("a", "whoosh", 0, 900), sound("b", "click", 2000, 2100), music("m", 0, 9000)];
  setShown(props({ sounds }), "sound", false);
  await done();
  expect(ops[0]).toMatchObject({
    op: "batch",
    ops: [
      { id: "a", muted: true },
      { id: "b", muted: true },
    ],
  });
  const off = sounds.map((s) => (s.kind === "music" ? s : { ...s, muted: true }));
  const blocks = blocksOf({ ...DOC, sounds: off }, DUR);
  expect([allMuted(blocks, "sound"), allMuted(blocks, "music"), allMuted([], "sound")]).toEqual([
    true,
    false,
    false,
  ]);
});

it("is found by the ask field", () => {
  const said = (q: string) => askRows(props(), q).map((r) => r.label);
  expect(said("whoosh")[0]).toBe("Add whoosh");
  expect(said("music")).toEqual(expect.arrayContaining(["Music"]));
});
