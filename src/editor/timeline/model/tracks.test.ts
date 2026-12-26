import { describe, expect, it } from "vitest";
import type { Block, BlockKind, TrackId } from "./blocks";
import { TRACK_OF } from "./blocks";
import { fitTracks, placeOf, rowAt, TRACK_H, tracksFor } from "./tracks";

const block = (kind: BlockKind, row = 0): Block => ({
  id: `${kind}${row}`,
  kind,
  track: TRACK_OF[kind],
  s: 0,
  e: 1000,
  row,
  label: "",
  hint: "",
  rampIn: 0,
  rampOut: 0,
});
const fit = (room: number, open: TrackId | null = null) => ({ room, open });
const EVERY: TrackId[] = ["film", "mic", "system", "zoom", "caption", "layout", "camera", "effect"];

describe("tracksFor", () => {
  it("shows only what the recording has, with effects last", () => {
    expect(tracksFor([], { mic: true, system: false, webcam: false })).toEqual([
      "film",
      "mic",
      "zoom",
      "caption",
      "effect",
    ]);
    expect(tracksFor([block("layout"), block("cam")], { mic: false, system: true, webcam: true })).toEqual([
      "film",
      "system",
      "zoom",
      "caption",
      "layout",
      "camera",
      "effect",
    ]);
  });
  const cam = { mic: false, system: false, webcam: true };
  it("always has a layout track when there is a camera, so there is somewhere to drop one", () => {
    expect(tracksFor([], cam)).toContain("layout");
  });
  it("has none without a camera, although every recording starts with a plain layout", () => {
    const plain = { ...block("layout"), label: "Corner" };
    expect(tracksFor([plain], { ...cam, webcam: false })).not.toContain("layout");
  });
  it("brings out the camera track for a camera move that is being carried", () => {
    expect(tracksFor([], cam)).not.toContain("camera");
    expect(tracksFor([], cam, "camera")).toContain("camera");
  });
});

describe("fitTracks", () => {
  const ids: TrackId[] = ["film", "zoom", "effect"];
  it("gives every track its full height when there is room, and fills what is left with empty rows", () => {
    const got = fitTracks(ids, [block("zoom", 1)], fit(300));
    expect(got.all.map((t) => [t.id, t.y, t.h, t.rows])).toEqual([
      ["film", 4, 64, 1],
      ["zoom", 72, 90, 2],
      ["effect", 166, 118, 4],
    ]);
  });
  it("never needs scrolling while every row can keep its smallest height", () => {
    const blocks = [block("fx", 3), block("zoom", 1)];
    for (let room = 290; room < 700; room += 7)
      for (const open of [null, "zoom", "effect"] as const)
        expect(fitTracks(EVERY, blocks, fit(room, open)).tall).toBeLessThanOrEqual(room);
  });
  it("keeps the track you work in big and shrinks the others", () => {
    const got = fitTracks(EVERY, [], fit(260, "zoom"));
    expect(got.all.find((t) => t.id === "zoom")!.rowH).toBe(TRACK_H.zoom);
    expect(got.all.filter((t) => t.id !== "zoom").every((t) => t.rowH < TRACK_H[t.id])).toBe(true);
  });
  it("offers one empty row to drop an effect on", () => {
    expect(fitTracks(ids, [block("fx", 4)], fit(180)).all[2].rows).toBe(6);
  });
  it("gives every row its own line however little room there is, and lets you scroll instead", () => {
    const got = fitTracks(ids, [block("fx", 5)], fit(70));
    expect(got.all[2]).toMatchObject({ rows: 6, rowH: 18 });
    expect(placeOf(got, "effect", 3)!.y - placeOf(got, "effect", 2)!.y).toBe(20);
    expect(got.tall).toBeGreaterThan(70);
  });
});

describe("rowAt", () => {
  const t = fitTracks(["zoom", "effect"], [block("zoom", 1), block("fx", 1)], fit(110));
  it("picks the row under the pointer and stops at the last one shown", () => {
    const fx = t.all[1];
    expect(rowAt(t, "effect", fx.y + (fx.rowH + 2) * 2 + 1)).toBe(2);
    expect(rowAt(t, "effect", 9000)).toBe(2);
    expect(rowAt(t, "effect", 0)).toBe(0);
    expect(rowAt(t, "zoom", 900)).toBe(1);
  });
});
