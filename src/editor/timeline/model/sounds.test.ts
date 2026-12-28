import { describe, expect, it } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { SOUNDS, STYLES } from "../../../shared/sound/catalog";
import { music, sound } from "../../../shared/sound/sound.fixture";
import type { SoundItem } from "../../../shared/sound/types";
import { DOC } from "../../shell/shellFixture";
import { findThings } from "../add/findThings";
import { opsForChanges, removeOps } from "./blockOps";
import { blocksOf, NO_COPY } from "./blocks";
import { MUSIC_THINGS, SOUND_THINGS } from "./soundThings";
import { addOp, keyOf, probeFor, spotFor, startFor } from "./things";
import { tracksFor, withSounds } from "./tracks";

const DUR = 20_000;
const doc = (sounds: SoundItem[], over: Partial<EditDoc> = {}): EditDoc => ({
  ...DOC,
  trim: { in_ms: 0, out_ms: 0 },
  sounds,
  ...over,
});
const blocks = (d: EditDoc) => blocksOf(d, DUR).filter((b) => b.kind === "sound" || b.kind === "music");
const whoosh = SOUND_THINGS.find((t) => t.sound!.kind === "whoosh")!;

describe("sounds on the timeline", () => {
  it("are blocks with their names, effects and music on tracks of their own", () => {
    const got = blocks(
      doc([sound("a", "click", 1000, 1100, { gain: 0.5, muted: true }), music("m", 0, 9000)]),
    );
    expect(got.map((b) => [b.id, b.track, b.label, b.s, b.e])).toEqual([
      ["a", "sound", "Mouse click", 1000, 1100],
      ["m", "music", "Warm electronic", 0, 9000],
    ]);
    expect(got[0]).toMatchObject({ muted: true, loud: 0.5 });
  });

  it("puts a sound that would lie under another one on the next row", () => {
    const got = blocks(doc([sound("a", "whoosh", 1000, 2000), sound("b", "whoosh", 1500, 2500)]));
    expect(got.map((b) => b.row)).toEqual([0, 1]);
  });

  it("draws music for the whole video from the first picture to the last", () => {
    const all = doc([music("m", 5000, 6000, { whole: true })], { trim: { in_ms: 1500, out_ms: 9000 } });
    expect(blocks(all)[0]).toMatchObject({ s: 1500, e: 9000 });
  });

  it("have tracks only once there is one, or one is being carried", () => {
    const has = { mic: false, system: false, webcam: false };
    expect(tracksFor(blocks(doc([])), has)).not.toContain("sound");
    expect(tracksFor(blocks(doc([])), has, "music")).toContain("music");
    const got = tracksFor(blocks(doc([sound("a", "click", 0, 90), music("m", 0, DUR)])), has);
    expect(got.slice(0, 3)).toEqual(["film", "sound", "music"]);
    const offered = blocks(doc([sound("a", "click", 0, 90)]));
    expect(tracksFor(withSounds([], offered), has)).toContain("sound");
  });

  it("moves an effect to another row, and music that was moved is no longer that of the whole video", () => {
    const [a, m] = blocks(doc([sound("a", "whoosh", 0, 900), music("m", 0, DUR, { whole: true })]));
    const to = (b: typeof a, s: number, row = 0) => ({ from: b, to: { ...b, s, row } });
    expect(opsForChanges([to(a, 100, 2)], [], DUR)).toEqual([
      { op: "update_sound", id: "a", start_ms: 100, end_ms: 900, layer: 2 },
    ]);
    expect(opsForChanges([to(m, 4000)], [], DUR)[0]).toMatchObject({ start_ms: 4000, whole: false });
    expect(removeOps(doc([sound("a", "whoosh", 0, 900)]), ["a"])).toEqual({ op: "remove_sound", id: "a" });
    expect(NO_COPY.has("music")).toBe(true);
  });
});

describe("sounds that can be added", () => {
  it("are every effect and every style, each with a name of its own for the cards", () => {
    expect([SOUND_THINGS.length, MUSIC_THINGS.length]).toEqual([SOUNDS.length, STYLES.length]);
    const keys = [...SOUND_THINGS, ...MUSIC_THINGS].map(keyOf);
    expect(new Set(keys).size).toBe(keys.length);
  });

  it("begin before the playhead, so that their strongest moment is on it", () => {
    expect(startFor(whoosh, 3000)).toBe(3000 - whoosh.sound!.hit);
    expect(whoosh.sound!.hit).toBeGreaterThan(100);
    expect(startFor(whoosh, 10)).toBe(0);
  });

  it("stack like effects do, in their full length", () => {
    const there = blocks(doc([sound("a", "whoosh", 3000, 4000)]));
    expect(spotFor(whoosh, there, DUR, 3200)).toEqual({ s: 3200, e: 3200 + whoosh.len, row: 1 });
    expect(addOp(whoosh, { s: 3200, e: 4100, row: 1 })).toEqual({
      op: "add_sound",
      kind: "whoosh",
      start_ms: 3200,
      end_ms: 4100,
      layer: 1,
    });
    expect(probeFor(whoosh).track).toBe("sound");
  });

  it("give music the free stretch it lands on, or the place of the music that is there", () => {
    const [warm] = MUSIC_THINGS;
    expect(spotFor(warm, [], DUR, 7000)).toEqual({ s: 0, e: DUR, row: 0 });
    const there = blocks(doc([music("m", 6000, 12_000)]));
    expect(spotFor(warm, there, DUR, 2000)).toEqual({ s: 0, e: 6000, row: 0 });
    expect(spotFor(warm, there, DUR, 8000)).toEqual({ s: 6000, e: 12_000, row: 0 });
    const nearly = blocks(doc([music("m", 500, DUR)]));
    expect(spotFor(warm, nearly, DUR, 100)).toEqual({ s: 500, e: DUR, row: 0 });
  });

  it("are found by what they are for", () => {
    const names = (q: string) => findThings([...MUSIC_THINGS, ...SOUND_THINGS], q).map((t) => t.name);
    expect(names("whoosh")[0]).toBe("Whoosh");
    expect(names("music").length).toBeGreaterThanOrEqual(STYLES.length);
  });
});
