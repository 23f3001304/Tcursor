import { describe, expect, it } from "vitest";
import { glide } from "./glide";
import { fit, grownAt, type Frame } from "./play";
import { HOP, hop, opening, OPENING, progress, rest, type Home } from "./poses";

const HOME: Home = { x: 0.9, y: 0.4, r: 0.6, from: -0.2 };
const FRAME: Frame = { room: [1.8, 1], corner: 0.1, view: 1.2, tilt: 0.1, lift: [1, 0, 0, 0, 0, -1] };

describe("the poses of the logo", () => {
  it("is the icon at 100 percent, and starts where the home says", () => {
    expect(progress(1, HOME).sun[1]).toBeCloseTo(HOME.y, 9);
    expect(progress(1, HOME).dawn).toBe(1);
    expect(progress(0, HOME).sun).toEqual([0.9, -0.2]);
    expect(progress(0, HOME).dawn).toBe(0);
    expect(progress(7).sun).toEqual(rest().sun);
  });

  it("starts under the horizon without a height of its own", () => {
    const { sun, sunR } = progress(0);
    expect(sun[1] + sunR).toBeLessThan(0);
  });

  it("opens as the recorder and ends as the icon", () => {
    expect(opening(0.6).morph).toBe(0);
    expect(opening(OPENING, HOME)).toEqual(rest(HOME));
    expect(opening(OPENING, HOME, 0).dawn).toBe(0);
  });

  it("does not jump when the opening ends", () => {
    const before = opening(OPENING - 0.001, HOME);
    expect(before.sun[1]).toBeCloseTo(HOME.y, 2);
    expect(before.sunR).toBeCloseTo(HOME.r, 2);
    expect(before.rise.every((v) => Math.abs(v) < 0.01)).toBe(true);
  });

  it("hops from rest to rest and stays in the picture", () => {
    expect(hop(-1, HOME)).toEqual(rest(HOME));
    expect(hop(HOP, HOME)).toEqual(rest(HOME));
    const high = Math.max(...Array.from({ length: 80 }, (_, i) => hop((i / 80) * HOP).sun[1]));
    expect(high).toBeGreaterThan(0.2);
    expect(high + rest().sunR).toBeLessThan(1.1);
  });
});

describe("a window that is the logo", () => {
  it("grows once the dot has left the recorder", () => {
    expect(grownAt(1)).toBe(0);
    expect(grownAt(3)).toBe(1);
  });

  it("stops wobbling when it is as large as the window", () => {
    const wobbly = { ...rest(), jelly: [1.2, 0.8] as [number, number] };
    expect(fit(wobbly, FRAME, 0).jelly).toEqual([1.2, 0.8]);
    expect(fit(wobbly, FRAME, 1).jelly).toEqual([1, 1]);
    expect(fit(wobbly, FRAME, 1).rise).toEqual([1, 0, 0, 0, 0, -1]);
    expect(fit(wobbly, undefined)).toBe(wobbly);
  });
});

describe("the glide of the sun", () => {
  const settle = (fps: number) => {
    const sun = glide(progress(0));
    for (let i = 0; i < fps * 3; i++) sun.follow(rest(), 1 / fps);
    return sun.pose(rest());
  };

  it("arrives, at any frame rate", () => {
    for (const fps of [30, 144]) {
      expect(settle(fps).sun[1]).toBeCloseTo(0, 2);
      expect(settle(fps).dawn).toBeCloseTo(1, 2);
    }
  });

  it("comes back after a push", () => {
    const sun = glide(rest());
    sun.push(2);
    sun.follow(rest(), 0.1);
    expect(sun.pose(rest()).sun[1]).toBeGreaterThan(0.05);
    for (let i = 0; i < 180; i++) sun.follow(rest(), 1 / 60);
    expect(sun.pose(rest()).sun[1]).toBeCloseTo(0, 2);
  });
});
