import { describe, expect, it } from "vitest";
import { ease } from "../../timeline/model/layoutTrack";
import { pointAt, progressToY, rampMs, rampX, SAMPLES_PER_RAMP, yToProgress } from "./graphCoords";
import { buildGraph, GRAPH_H, GRAPH_W, shownMs, type GraphInput } from "./graphModel";

const pts = (d: string): [number, number][] =>
  d
    .replace(/^M\s*/, "")
    .split(" L ")
    .map((s) => s.trim().split(/\s+/).map(Number) as [number, number]);

const ZOOM: GraphInput = {
  lane: "zoom",
  startMs: 0,
  endMs: 3000,
  rampIn: { easing: "smooth", durMs: 450 },
  rampOut: { easing: "ease_out", durMs: 700 },
  peak: 2,
};
const CAM: GraphInput = {
  lane: "cam",
  startMs: 1000,
  endMs: 1350,
  rampIn: { easing: "smooth", durMs: 350 },
  rampOut: null,
  peak: 1,
};

describe("where the ramps sit", () => {
  it("starts at the left, ends at the right and holds in between", () => {
    const m = buildGraph(ZOOM);
    const [rin, rout] = m.ramps;
    expect([m.width, m.height]).toEqual([GRAPH_W, GRAPH_H]);
    expect([rin.which, rout.which]).toEqual(["in", "out"]);
    expect(rin.x0).toBe(m.plot.x);
    expect(rout.x1).toBeCloseTo(m.plot.x + m.plot.w, 2);
    expect(m.hold).toEqual({ x0: rin.x1, x1: rout.x0 });
  });

  it("draws both ramps to the same scale", () => {
    const [rin, rout] = buildGraph(ZOOM).ramps;
    expect((rin.x1 - rin.x0) / (rout.x1 - rout.x0)).toBeCloseTo(450 / 700, 2);
  });

  it("shortens a long hold so the ramps keep room to be shaped", () => {
    const long = { ...ZOOM, endMs: 60_000 };
    const m = buildGraph(long, 212);
    const wide = m.ramps.reduce((n, r) => n + r.x1 - r.x0, 0);
    expect(shownMs(long)).toBeLessThan(2000);
    expect(wide / m.plot.w).toBeGreaterThan(0.6);
  });

  it("a camera move is one ramp over its whole span, with no hold", () => {
    const m = buildGraph(CAM);
    expect(m.ramps).toHaveLength(1);
    expect(m.hold).toBeNull();
    expect(m.ramps[0].x1).toBeCloseTo(m.plot.x + m.plot.w, 2);
  });
});

describe("the curves are the ones the video uses", () => {
  it("draws the in ramp through ease()", () => {
    const m = buildGraph(ZOOM);
    const p = pts(m.ramps[0].path);
    expect(p).toHaveLength(SAMPLES_PER_RAMP + 1);
    for (const i of [0, 32, 64])
      expect(p[i][1]).toBeCloseTo(progressToY(m, "in", ease("smooth", i / SAMPLES_PER_RAMP)), 1);
    expect(p[0][1]).toBeCloseTo(m.restY, 1);
    expect(p[64][1]).toBeCloseTo(m.peakY, 1);
  });

  it("draws the out ramp backwards, from the peak to rest", () => {
    const m = buildGraph(ZOOM);
    const p = pts(m.ramps[1].path);
    for (const i of [0, 16, 48])
      expect(p[i][1]).toBeCloseTo(progressToY(m, "out", ease("ease_out", i / SAMPLES_PER_RAMP)), 1);
    expect(p[0][1]).toBeCloseTo(m.peakY, 1);
    expect(p[SAMPLES_PER_RAMP][1]).toBeCloseTo(m.restY, 1);
  });

  it("gives room to an overshoot instead of clipping it", () => {
    const over = { ...ZOOM, rampIn: { easing: "keys(0 0 0 0 0.2 1.4 b,1 1 -0.3 0 0 0 b)", durMs: 450 } };
    const m = buildGraph(over);
    const top = Math.min(...pts(m.ramps[0].path).map((q) => q[1]));
    expect(top).toBeGreaterThan(m.plot.y);
    expect(top).toBeLessThan(m.peakY);
  });

  it("fills from rest to rest", () => {
    const m = buildGraph(ZOOM);
    const p = pts(m.area.replace(/ Z$/, ""));
    expect(p[0]).toEqual([m.ramps[0].x0, m.restY]);
    expect(p[p.length - 1]).toEqual([m.ramps[1].x1, m.restY]);
  });
});

describe("points you can drag", () => {
  it("a keys curve gets its dots and its handles", () => {
    const m = buildGraph({
      ...ZOOM,
      rampIn: { easing: "keys(0 0 0 0 0.333 0 b,1 1 -0.333 0 0 0 b)", durMs: 450 },
    });
    const r = m.ramps[0];
    expect(r.editable).toBe(true);
    const [a, b] = r.keys!;
    expect(a.x).toBeCloseTo(r.x0, 2);
    expect(b.x).toBeCloseTo(r.x1, 2);
    expect(a.outX - a.x).toBeCloseTo((r.x1 - r.x0) * 0.333, 1);
  });

  it("a named curve has no dots yet but is editable, a spring is neither", () => {
    expect(buildGraph(ZOOM).ramps[0]).toMatchObject({ keys: null, editable: true });
    const spring = buildGraph({ ...ZOOM, rampIn: { easing: "spring(140,7,1)", durMs: 450 } });
    expect(spring.ramps[0]).toMatchObject({ keys: null, editable: false });
  });
});

it("hints at each neighbour in the gutter outside the span", () => {
  expect(buildGraph(ZOOM).ghosts).toHaveLength(0);
  const m = buildGraph({
    ...ZOOM,
    prev: { endMs: -200, easingOut: "smooth", durMs: 400 },
    next: { startMs: 3200, easingIn: "smooth", durMs: 400 },
  });
  const [before, after] = m.ghosts.map(pts);
  expect(before[0][0]).toBeCloseTo(0, 1);
  expect(before[before.length - 1]).toEqual([m.plot.x, m.restY]);
  expect(after[0][0]).toBeCloseTo(m.plot.x + m.plot.w, 1);
  expect(after[0][1]).toBe(m.restY);
  expect(after[after.length - 1][0]).toBeCloseTo(m.width, 1);
  expect(after[after.length - 1][1]).toBeLessThan(m.restY);
  expect(before[0][1]).toBeLessThan(m.restY);
});

describe("reading a point back", () => {
  it("a ramp length and its x round-trip from either side", () => {
    const m = buildGraph(ZOOM);
    for (const which of ["in", "out"] as const)
      for (const ms of [0, 120, 700]) expect(rampMs(m, which, rampX(m, which, ms))).toBeCloseTo(ms, 6);
    expect(rampX(m, "in", 450)).toBeCloseTo(m.ramps[0].x1, 1);
    expect(rampX(m, "out", 700)).toBeCloseTo(m.ramps[1].x0, 1);
  });

  it("progress and its y round-trip, mirrored on the out ramp", () => {
    const m = buildGraph(ZOOM);
    for (const v of [0, 0.25, 1, 1.2])
      for (const which of ["in", "out"] as const)
        expect(yToProgress(m, which, progressToY(m, which, v))).toBeCloseTo(v, 6);
    expect(progressToY(m, "in", 1)).toBeCloseTo(m.peakY, 6);
    expect(progressToY(m, "out", 1)).toBeCloseTo(m.restY, 6);
  });

  it("puts the playhead on the curve, and nowhere outside the span", () => {
    const long = { ...ZOOM, endMs: 20_000 };
    const m = buildGraph(long);
    expect(pointAt(m, long, 0)).toEqual([m.plot.x, m.restY]);
    expect(pointAt(m, long, 225)![1]).toBeCloseTo((m.restY + m.peakY) / 2, 1);
    expect(pointAt(m, long, 9000)![1]).toBe(m.peakY);
    expect(pointAt(m, long, 20_000)![0]).toBeCloseTo(m.plot.x + m.plot.w, 6);
    expect(pointAt(m, long, 20_001)).toBeNull();
    expect(pointAt(buildGraph(CAM), CAM, 999)).toBeNull();
  });
});
