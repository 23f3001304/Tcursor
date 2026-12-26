import { describe, expect, it } from "vitest";
import { drawRing } from "./previewDraw";

function record() {
  const strokes: { half: number; alpha: number }[] = [];
  const calls: string[] = [];
  const state = { lineWidth: 1, globalAlpha: 1, strokeStyle: "" };
  const ctx = new Proxy(state, {
    get: (s, k: string) => {
      if (k in s) return s[k as keyof typeof s];
      return () => {
        calls.push(k);
        if (k === "stroke") strokes.push({ half: s.lineWidth / 2, alpha: s.globalAlpha });
      };
    },
  }) as unknown as CanvasRenderingContext2D;
  return { ctx, strokes, calls, state };
}

const covered = (strokes: { half: number; alpha: number }[], depth: number) =>
  1 - strokes.reduce((left, s) => (depth < s.half ? left * (1 - s.alpha) : left), 1);

const band = (ring: number, depth: number) => Math.min(1, Math.max(0, (ring - depth) / Math.max(ring, 1)));

describe("drawRing (Rust composite.wgsl's band)", () => {
  it("is full at the edge of the panel and fades to nothing at its own width", () => {
    for (const ring of [0.6, 1, 3.5, 9, 40]) {
      const { ctx, strokes } = record();
      drawRing(ctx, 10, 10, 200, 100, 20, ring, [255, 0, 0]);
      const step = Math.max(1 / strokes.length, 0) / 2 + 1e-9;
      for (let d = 0.01; d < ring; d += ring / 37)
        expect(Math.abs(covered(strokes, d) - band(ring, d)), `${ring} at ${d}`).toBeLessThanOrEqual(step);
      expect(covered(strokes, ring)).toBe(0);
    }
  });

  it("stays inside the panel and costs a dozen strokes at most", () => {
    const { ctx, strokes, calls, state } = record();
    drawRing(ctx, 10, 10, 200, 100, 20, 60, [1, 2, 3]);
    expect(strokes.length).toBeLessThanOrEqual(12);
    expect(calls.indexOf("clip")).toBeLessThan(calls.indexOf("stroke"));
    expect([calls[0], calls[calls.length - 1]]).toEqual(["save", "restore"]);
    expect(state.strokeStyle).toBe("rgb(1, 2, 3)");
  });

  it("draws nothing for a ring of no width", () => {
    const { ctx, calls } = record();
    drawRing(ctx, 0, 0, 10, 10, 2, 0, [1, 2, 3]);
    expect(calls).toEqual([]);
  });
});
