import { expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { music, sound } from "../../../shared/sound/sound.fixture";
import type { SoundItem } from "../../../shared/sound/types";
import { DOC, editsFor } from "../../shell/shellFixture";
import { MUSIC_THINGS } from "../../timeline/model/soundThings";

const DUR = 20_000;
const [style] = MUSIC_THINGS;

async function place(sounds: SoundItem[], at: number) {
  let doc: EditDoc = { ...DOC, trim: { in_ms: 0, out_ms: 0 }, sounds };
  const ops: EditOp[] = [];
  const pick = vi.fn();
  const apply = async (op: EditOp) => {
    ops.push(op);
    if (op.op === "add_sound") doc = { ...doc, sounds: [...sounds, music("new", op.start_ms, op.end_ms)] };
    return doc;
  };
  const edits = editsFor(doc, { apply, doc: () => doc, dur: () => DUR, pick, time: () => at });
  await edits.add(style);
  return { ops, picked: pick.mock.lastCall?.[0] };
}

it("goes with the whole video when it has it for itself", async () => {
  const { ops, picked } = await place([], 5000);
  expect(ops[0]).toMatchObject({ op: "add_sound", kind: "music", start_ms: 0, end_ms: DUR, whole: true });
  expect(picked).toEqual(["new"]);
});

it("takes a free stretch as it is, and leaves the other music alone", async () => {
  const { ops } = await place([music("m", 8000, DUR)], 1000);
  expect(ops[0]).toMatchObject({ op: "add_sound", start_ms: 0, end_ms: 8000, whole: false });
});

it("changes the style of the music that is there, instead of two at once", async () => {
  const { ops, picked } = await place([music("m", 0, DUR, { whole: true })], 1000);
  expect(ops).toEqual([{ op: "update_sound", id: "m", music: { style: style.sound!.style } }]);
  expect(picked).toEqual(["m"]);
});

it("cannot cut an effect in two, but music", () => {
  const at = (sounds: SoundItem[], id: string) =>
    editsFor({ ...DOC, sounds }, { dur: () => DUR, picks: () => [id], time: () => 500 }).canSplit();
  expect(at([sound("s", "whoosh", 0, 1000)], "s")).toBe(false);
  expect(at([music("m", 0, 1000)], "m")).toBe(true);
});
