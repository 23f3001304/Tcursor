import { describe, expect, it } from "vitest";
import { follow } from "./filmSound";

const at = (currentTime: number, playbackRate = 1) => ({ currentTime, playbackRate }) as HTMLMediaElement;

describe("the added sounds beside the picture", () => {
  it("jumps when the film was moved on", () => {
    const el = at(2);
    follow(el, 9000);
    expect([el.currentTime, el.playbackRate]).toEqual([9, 1]);
  });

  it("catches a small difference up without a jump, in both directions", () => {
    const [late, early] = [at(2), at(2.2)];
    follow(late, 2100);
    follow(early, 2100);
    expect([late.currentTime, early.currentTime]).toEqual([2, 2.2]);
    expect(late.playbackRate).toBeGreaterThan(1);
    expect(early.playbackRate).toBeLessThan(1);
    expect(Math.abs(late.playbackRate - 1)).toBeLessThan(0.01);
  });

  it("keeps catching up until it is close, and then runs at its own pace again", () => {
    const el = at(2, 1.005);
    follow(el, 2040);
    expect(el.playbackRate).toBe(1.005);
    follow(el, 2010);
    expect(el.playbackRate).toBe(1);
  });
});
