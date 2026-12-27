import { describe, expect, it } from "vitest";
import { look } from "../../../../shared/looks/look.fixture";
import type { Look } from "../../../../shared/looks/types";
import { madeOf, readyOf } from "../../../../shared/made/recipes";
import { groundOf } from "./ground";

const text = (more: Partial<Look> = {}): Look => ({
  ...look("k", "free-text", 0, 4000),
  words: { text: "Hello" },
  ...more,
});
const made = (key: string) => madeOf(readyOf(key)!);

describe("the background of a text", () => {
  it("is its own while no effect lies on it", () => {
    const none = groundOf(text())!;
    expect([none.much, none.paint("#112233")]).toEqual([0, { words: { behind: { tone: "#112233" } } }]);
    const half = groundOf(text({ words: { text: "", behind: { tone: "#112233", much: 0.5 } } }))!;
    const off = groundOf(text({ words: { text: "", behind: { tone: "#112233", much: 0 } } }))!;
    expect(off.paint("#112233")).toEqual({ words: { behind: { tone: "#112233", much: 1 } } });
    expect([half.tone, half.much, half.set(0)]).toEqual(["#112233", 0.5, { words: { behind: { much: 0 } } }]);
  });

  it("is the slider of an effect that has one", () => {
    const k = text({ made: made("cut-letters") });
    expect(groundOf(k)).toMatchObject({ much: 1, tone: k.made!.tones![0] });
    expect(groundOf(k)!.set(0)).toEqual({ set: { ground: 0 } });
    const off = groundOf({ ...k, set: { ground: 0 } })!;
    expect(off.much).toBe(0);
    expect(off.paint("#112233")).toEqual({ made: { tones: ["#112233"] }, set: { ground: 1 } });
  });

  it("is what an effect lays under its sheets, and leaves the other colours alone", () => {
    const k = text({ made: made("deep-echo") });
    const [, ...rest] = k.made!.tones!;
    expect(groundOf(k)!.paint("#112233")).toEqual({ made: { tones: ["#112233", ...rest] } });
    expect(groundOf(k)!.set(0)).toEqual({ made: { ground: 0 } });
    const off = groundOf({ ...k, made: { ...k.made!, ground: 0 } })!;
    expect(off.paint("#112233")).toEqual({ made: { tones: ["#112233", ...rest], ground: null } });
  });

  it("is nothing for an effect that shows the picture", () => {
    expect(groundOf({ ...look("k", "made-cut", 0, 900), made: made("dive") })).toBeNull();
  });
});
