import { describe, expect, it } from "vitest";
import { parseSpring, spring } from "../../shared/math/spring";
import { bounceOf, springWith } from "./bounce";
import { PRESETS } from "./presets";

const peak = (s: [number, number, number]) =>
  Math.max(...Array.from({ length: 200 }, (_, i) => spring(...s, i / 200)));

describe("bounce", () => {
  it("reads back what it wrote", () => {
    for (const b of [0, 0.25, 0.74, 1]) expect(bounceOf(parseSpring(springWith(b))!)).toBeCloseTo(b, 2);
  });
  it("goes past the end only when there is some", () => {
    expect(peak(parseSpring(springWith(0))!)).toBeLessThanOrEqual(1);
    expect(peak(parseSpring(springWith(0.8))!)).toBeGreaterThan(1.1);
  });
  it("shows the Bouncy preset as mostly bounce", () => {
    const bouncy = PRESETS.find((p) => p.id === "bouncy")!;
    expect(bounceOf(parseSpring(bouncy.easing)!)).toBeCloseTo(0.74, 2);
  });
});
