import { describe, expect, it } from "vitest";
import { TRACK_OF, type Block, type BlockKind } from "../../model/blocks";
import { layoutThing, PIECES, probeFor, thingOf } from "../../model/things";
import { fitTracks } from "../../model/tracks";
import { Viewport } from "../view/viewport";
import { dropSpot, type Scene } from "./hit";

const block = (id: string, kind: BlockKind, s: number, e: number, row = 0): Block => ({
  id,
  kind,
  track: TRACK_OF[kind],
  s,
  e,
  row,
  label: "",
  hint: "",
  rampIn: 0,
  rampOut: 0,
});
const scene = (blocks: Block[]): Scene => {
  const view = new Viewport();
  view.resize(1000, 300, 20_000);
  return {
    view,
    blocks,
    tracks: fitTracks(["film", "zoom", "layout", "effect"], blocks, { room: 300, open: null }),
  };
};

describe("dropSpot", () => {
  it("puts an effect exactly where it is dropped, on the row under one that is already there", () => {
    const under = scene([block("a", "fx", 0, 9000)]);
    expect(dropSpot(under, probeFor(thingOf("blur")), 0, 3000)).toEqual({ s: 3000, e: 7000, row: 1 });
    expect(dropSpot(under, probeFor(thingOf("blur")), 0, 12_000)).toEqual({ s: 12_000, e: 16_000, row: 0 });
  });
  it("puts a layout on top of the one every recording starts with", () => {
    const full = scene([block("l0", "layout", 0, 20_000)]);
    expect(dropSpot(full, probeFor(layoutThing("presenter")), 0, 5000)).toEqual({ s: 5000, e: 9000, row: 1 });
    expect(dropSpot(full, probeFor(layoutThing("camera")), 0, 0)).toEqual({ s: 0, e: 4000, row: 1 });
  });
  it("keeps the whole length at the end of the video, and fits a video shorter than it", () => {
    expect(dropSpot(scene([]), probeFor(thingOf("zoom")), 0, 19_500)).toEqual({
      s: 17_000,
      e: 20_000,
      row: 0,
    });
    const tiny = scene([]);
    tiny.view.resize(1000, 300, 1000);
    expect(dropSpot(tiny, probeFor(thingOf("zoom")), 0, 700)).toEqual({ s: 0, e: 1000, row: 0 });
  });
  it("moves a cut beside another one, because two cuts would become one", () => {
    const got = dropSpot(scene([block("c", "cut", 4000, 8000)]), probeFor(PIECES[1]), 0, 5000);
    expect(got).toEqual({ s: 8000, e: 12_000, row: 0 });
  });
});
