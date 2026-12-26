import { describe, expect, it } from "vitest";
import { WheelReader, type WheelLike } from "./wheel";

const at = (over: Partial<WheelLike>): WheelLike => ({
  deltaX: 0,
  deltaY: 0,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  timeStamp: 0,
  ...over,
});

describe("WheelReader", () => {
  it("zooms with the wheel, in when it rolls away from you and out when it rolls back", () => {
    const wheel = new WheelReader();
    const near = wheel.read(at({ deltaY: -100 }));
    const far = wheel.read(at({ deltaY: 100, timeStamp: 900 }));
    expect(near.kind === "zoom" && near.by).toBeGreaterThan(1);
    expect(far.kind === "zoom" && far.by).toBeLessThan(1);
  });
  it("slides with Shift, and with a sideways swipe", () => {
    expect(new WheelReader().read(at({ deltaY: 100, shiftKey: true }))).toEqual({ kind: "side", px: 100 });
    expect(new WheelReader().read(at({ deltaX: 40, deltaY: 6 }))).toEqual({ kind: "side", px: 40 });
  });
  it("keeps to one job for a whole swipe, then decides again", () => {
    const wheel = new WheelReader();
    wheel.read(at({ deltaX: 40, deltaY: 6 }));
    expect(wheel.read(at({ deltaX: 3, deltaY: 30, timeStamp: 60 })).kind).toBe("side");
    expect(wheel.read(at({ deltaX: 3, deltaY: 30, timeStamp: 600 })).kind).toBe("zoom");
  });
  it("always zooms on a pinch", () => {
    expect(new WheelReader().read(at({ deltaX: 9, deltaY: 4, ctrlKey: true })).kind).toBe("zoom");
  });
});
