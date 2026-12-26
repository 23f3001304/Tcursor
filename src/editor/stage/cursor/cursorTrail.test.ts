import { describe, expect, it } from "vitest";
import { reach, smear, type Trail } from "./cursorTrail";

const line = (stepMs: number, pxAMs: number): Trail => {
  const t: Trail = [];
  for (let ms = 0; ms <= 300; ms += stepMs) reach(t, ms, [ms * pxAMs, 0]);
  return t;
};

const length = (t: Trail): number => {
  const head = t[t.length - 1].x;
  return head - (smear(t, 40, 1)[0]?.x ?? head);
};

describe("the pointer's trail (Rust cursor/draw/trail_tests.rs)", () => {
  it("is as long at thirty pictures a second as at a hundred and twenty", () => {
    const [slow, fast] = [length(line(30, 2)), length(line(10, 2))];
    expect(Math.abs(slow - fast)).toBeLessThan(12);
    expect(Math.abs(fast - 200)).toBeLessThan(12);
  });

  it("is one stroke and not a row of copies", () => {
    const at = smear(line(30, 3), 40, 1);
    const widest = Math.max(...at.slice(1).map((s, i) => s.x - at[i].x));
    expect(widest).toBeGreaterThan(0);
    expect(widest).toBeLessThan(12);
    expect(at.length).toBeLessThanOrEqual(40);
  });

  it("fades towards its end and is as dark at any speed", () => {
    const dark = (speed: number) => {
      const near = smear(line(10, speed), 40, 0.8).filter((s) => 300 * speed - s.x < 24);
      return 1 - near.reduce((left, s) => left * (1 - s.alpha), 1);
    };
    expect(dark(1)).toBeGreaterThan(0.1);
    expect(Math.abs(dark(1) - dark(4))).toBeLessThan(0.12);
    const at = smear(line(10, 2), 40, 0.8);
    expect(at.slice(1).every((s, i) => at[i].alpha <= s.alpha)).toBe(true);
  });

  it("leaves nothing for a resting pointer, a blur of none or an empty trail", () => {
    expect(smear(line(10, 0), 40, 1)).toEqual([]);
    expect(smear(line(10, 2), 40, 0)).toEqual([]);
    expect(smear([], 40, 1)).toEqual([]);
  });

  it("is gone a tenth of a second after the stop", () => {
    const t = line(10, 2);
    for (let ms = 310; ms <= 410; ms += 10) reach(t, ms, [600, 0]);
    expect(smear(t, 40, 1)).toEqual([]);
  });

  it("forgets what comes after when time goes back", () => {
    const t = line(10, 2);
    reach(t, 100, [0, 0]);
    expect(Math.max(0, ...smear(t, 40, 1).map((s) => s.x))).toBeLessThan(200);
  });
});
