import { describe, expect, it } from "vitest";
import { Viewport } from "./viewport";

const view = (dur = 60_000) => {
  const v = new Viewport();
  v.resize(1024, 300, dur);
  return v;
};
const settle = (v: Viewport) => {
  for (let i = 0; i < 200; i++) v.step(1 / 60);
};

describe("Viewport", () => {
  it("starts with the whole recording in view, a little in from the edge", () => {
    const v = view();
    expect(v.x(0)).toBeCloseTo(8);
    expect(v.x(60_000)).toBeCloseTo(1008);
    expect([v.whole, v.share]).toEqual([true, 0]);
  });

  it("keeps the spot under the pointer still while zooming", () => {
    const v = view();
    const t = v.t(700);
    v.zoomTo(v.scale * 3, t, 700);
    settle(v);
    expect(v.x(t)).toBeCloseTo(700, 0);
    expect(v.whole).toBe(false);
  });

  it("cannot be zoomed out past the whole recording or scrolled off either end", () => {
    const v = view();
    v.zoomTo(1e-9, 0);
    expect(v.toScale).toBeCloseTo(v.least);
    v.zoomTo(v.least * 4, 30_000);
    v.slideBy(1e9);
    settle(v);
    expect(v.x(60_000)).toBeCloseTo(1008);
    v.slideBy(-1e9);
    settle(v);
    expect(v.x(0)).toBeCloseTo(8);
  });

  it("still gives a short clip room to zoom in", () => {
    const v = view(3000);
    expect(v.most).toBeGreaterThan(v.least * 5.9);
  });

  it("has nothing to scroll up or down unless the tracks are taller than the timeline", () => {
    const v = view();
    v.rollTo(5000);
    expect(v.y).toBe(0);
    v.bottom = 40;
    expect(v.still).toBe(false);
    v.rollTo(5000);
    expect(v.y).toBe(40);
    v.rollIn(10, 20);
    expect(v.toY).toBe(10);
  });

  it("stays fitted when the window grows, and keeps its zoom when it is zoomed in", () => {
    const v = view();
    v.resize(1500, 300, 60_000);
    expect(v.x(60_000)).toBeCloseTo(1484);
    v.zoomTo(0.1, 0);
    settle(v);
    v.resize(1200, 300, 60_000);
    expect(v.toScale).toBeCloseTo(0.1);
  });

  it("coasts after a throw and then stops by itself", () => {
    const v = view();
    v.zoomTo(0.2, 30_000);
    settle(v);
    const from = v.at;
    v.throwBy(900, 0);
    settle(v);
    const rest = v.at;
    expect(rest).toBeGreaterThan(from);
    expect(v.step(1 / 60).moved).toBe(false);
  });

  it("turns the page when the playhead nears the right edge", () => {
    const v = view();
    expect(v.follow(59_000)).toBe(false);
    v.zoomTo(0.2, 0);
    settle(v);
    expect(v.follow(1000)).toBe(false);
    expect(v.follow(v.t(1000))).toBe(true);
  });
});
