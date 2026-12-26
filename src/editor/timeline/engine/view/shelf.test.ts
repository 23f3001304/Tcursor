import { describe, expect, it } from "vitest";
import type { TrackId } from "../../model/blocks";
import { fitTracks } from "../../model/tracks";
import { Shelf } from "./shelf";

const IDS: TrackId[] = ["film", "zoom", "caption", "effect"];
const lay = (open: TrackId | null) => fitTracks(IDS, [], { room: 130, open });
const heights = (s: Shelf) => s.shown.all.map((t) => t.rowH);

describe("Shelf", () => {
  it("starts where it should be, then glides to a new shape and stops exactly on it", () => {
    const shelf = new Shelf();
    shelf.aim(lay(null), false);
    expect(shelf.shown).toEqual(lay(null));
    const before = heights(shelf);
    shelf.aim(lay("zoom"), false);
    expect(shelf.step(1 / 60)).toBe(true);
    expect(heights(shelf)[1]).toBeGreaterThan(before[1]);
    expect(heights(shelf)[1]).toBeLessThan(shelf.goal.all[1].rowH);
    for (let i = 0; i < 90; i++) shelf.step(1 / 60);
    expect(shelf.shown).toBe(shelf.goal);
    expect(shelf.step(1 / 60)).toBe(false);
  });
  it("goes there at once when asked, as when the timeline is being resized", () => {
    const shelf = new Shelf();
    shelf.aim(lay(null), false);
    shelf.aim(lay("zoom"), true);
    expect(shelf.shown).toBe(shelf.goal);
  });
});
