import { describe, expect, it } from "vitest";
import { inPlaces, isPalette, PALETTES } from "./palettes";

const named = (name: string) => PALETTES.find((p) => p.name === name)!;

describe("the ready palettes", () => {
  it("go from dark to light and fit into an effect", () => {
    for (const p of PALETTES) {
      expect(p.tones.length).toBeGreaterThan(1);
      expect(p.tones.length).toBeLessThanOrEqual(6);
      expect(inPlaces(p, p.tones)).toEqual(p.tones);
      expect(p.tones.every((t) => /^#[0-9a-f]{6}$/.test(t))).toBe(true);
    }
  });

  it("keep paper lighter than ink, whichever comes first", () => {
    expect(inPlaces(named("Blue print"), ["#ffffff", "#000000"])).toEqual(["#f3efe4", "#1b2a5e"]);
    expect(inPlaces(named("Blue print"), ["#000000", "#ffffff"])).toEqual(["#1b2a5e", "#f3efe4"]);
  });

  it("give two of many colours their ends, and know when they are on", () => {
    const harbour = named("Harbour");
    const two = inPlaces(harbour, ["#000000", "#ffffff"]);
    expect(two).toEqual(["#14213d", "#f7f1e1"]);
    expect([isPalette(harbour, two), isPalette(harbour, ["#000000", "#ffffff"])]).toEqual([true, false]);
  });
});
