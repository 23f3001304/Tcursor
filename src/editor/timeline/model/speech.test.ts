import { describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { buildTimeMap, identityMap } from "../../../shared/math/remap";
import { said, voice } from "../../../shared/sound/sound.fixture";
import type { SoundItem } from "../../../shared/sound/types";
import { DOC, editsFor } from "../../shell/shellFixture";
import { opsForChanges } from "./blockOps";
import { blocksOf } from "./blocks";
import { PAUSE_MS, speechOp } from "./speech";
import { tracksFor } from "./tracks";

const DUR = 20_000;
const [one, two] = [said("one two"), said("three four")];
const docOf = (sounds: SoundItem[]): EditDoc => ({ ...DOC, trim: { in_ms: 0, out_ms: 0 }, sounds });
const voices = (sounds: SoundItem[]) => blocksOf(docOf(sounds), DUR).filter((b) => b.kind === "voice");
const starts = (op: EditOp | null) =>
  (op?.op === "batch" ? op.ops : op ? [op] : []).map((o) => (o.op === "add_sound" ? o.start_ms : -1));

describe("what was said", () => {
  it("is a block with its words, on a track of its own above the sounds", () => {
    const all = voices([voice("a", 1000, one), voice("b", 1500, two, { muted: true })]);
    expect(all.map((b) => [b.track, b.label, b.row, b.muted])).toEqual([
      ["voice", "one two", 0, undefined],
      ["voice", "three four", 1, true],
    ]);
    const tracks = tracksFor(all, { mic: true, system: false, webcam: false });
    expect(tracks.slice(0, 3)).toEqual(["film", "mic", "voice"]);
  });

  it("moves like another sound, and is cut in two by an edit of its own", async () => {
    const [b] = voices([voice("a", 1000, one)]);
    const to = { ...b, s: 3000, e: 4000 };
    expect(opsForChanges([{ from: b, to }], [], DUR)).toEqual([
      { op: "update_sound", id: "a", start_ms: 3000, end_ms: 4000 },
    ]);
    const apply = vi.fn(async () => null);
    const edits = editsFor(docOf([voice("a", 1000, one)]), { apply, dur: () => DUR, picks: () => ["a"] });
    await edits.split(1450);
    expect(apply).toHaveBeenCalledWith({ op: "split_speech", id: "a", at_ms: 1450 });
  });
});

describe("laying it on the timeline", () => {
  it("puts one after another, with a pause", () => {
    const op = speechOp([one, two], 2000, [], identityMap(DUR));
    expect(starts(op)).toEqual([2000, 3000 + PAUSE_MS]);
  });

  it("waits until what is said there is over", () => {
    const all = voices([voice("a", 1000, one), voice("b", 2400, two)]);
    expect(starts(speechOp([one], 1200, all, identityMap(DUR)))).toEqual([3400 + PAUSE_MS]);
    expect(starts(speechOp([one], 9000, all, identityMap(DUR)))).toEqual([9000]);
  });

  it("goes on where the film goes on after a cut", () => {
    const map = buildTimeMap(
      { in_ms: 0, out_ms: 0 },
      [{ id: "c", start_ms: 2500, end_ms: 5000 }],
      [],
      [],
      DUR,
    );
    expect(starts(speechOp([one, two], 2000, [], map))).toEqual([2000, 6000]);
  });

  it("is nothing when nothing was said", () => {
    expect(speechOp([], 0, [], identityMap(DUR))).toBeNull();
  });
});
