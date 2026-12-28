import { describe, expect, it } from "vitest";
import type { Clip } from "../../../shared/edit";
import { emptyDoc } from "../../../shared/math/remap.fixture";
import { timeMapOf } from "../../../shared/math/scenes";
import { clipTick, mediaMs, needsOutClock, playFrom, sceneTick } from "./outClock";

const clip = (id: string, src_in_ms: number, src_out_ms: number): Clip => ({
  id,
  src_in_ms,
  src_out_ms,
  transition_in_ms: 0,
});
const film = (...clips: Clip[]) => timeMapOf({ ...emptyDoc(), clip_ms: 10_000, clips }, 10_000);
const scene = clip("s", 10_000, 12_000);
const whole = clip("r", 0, 10_000);

describe("the clock in a scene", () => {
  it("runs by itself while the recording rests", () => {
    const map = film(scene, whole);
    expect(sceneTick(map, 500, 16)).toEqual({ tOut: 516, t: 10_516, seekTo: null, ended: false });
    expect(sceneTick(map, 3000, 16)).toBeNull();
  });

  it("goes to the recording when the scene is over", () => {
    expect(sceneTick(film(scene, whole), 1990, 16)).toEqual({ tOut: 2000, t: 0, seekTo: 0, ended: false });
  });

  it("goes from one scene to the next, and ends with the last one", () => {
    const map = film(whole, scene, clip("t", 12_000, 13_000));
    expect(sceneTick(map, 11_990, 20)).toEqual({ tOut: 12_010, t: 12_010, seekTo: null, ended: false });
    expect(sceneTick(map, 12_990, 20)).toEqual({ tOut: 13_000, t: 12_999, seekTo: null, ended: true });
  });

  it("enters a scene without sending the recording after it", () => {
    const map = film(clip("a", 0, 4000), scene, clip("b", 4000, 10_000));
    expect(clipTick(map, 3990, 4004)).toEqual({ tOut: 4000, t: 10_000, seekTo: null, ended: false });
  });

  it("is needed for a film that is nothing but one scene", () => {
    expect(needsOutClock(film(scene))).toBe(true);
    expect(needsOutClock(film(whole))).toBe(false);
  });
});

describe("the end of the video", () => {
  it("counts as the end of its part, even when it stops a little early", () => {
    const map = film(whole, scene);
    const at = mediaMs(map, { currentTime: 9.96, ended: true });
    expect(clipTick(map, 9950, at)).toMatchObject({ tOut: 10_000, t: 10_000, ended: false });
    expect(mediaMs(map, { currentTime: 9.96, ended: false })).toBe(9960);
  });
});

describe("where playing begins", () => {
  it("is the start again after the end, in the order of the film", () => {
    const map = film(clip("b", 5000, 10_000), clip("a", 0, 5000));
    expect(playFrom(map, 4999)).toBe(5000);
    expect(playFrom(map, 7000)).toBe(7000);
    expect(playFrom(film(clip("a", 2000, 4000)), 0)).toBe(2000);
  });
});
