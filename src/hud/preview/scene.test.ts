import { describe, expect, it } from "vitest";
import { DEFAULT_APPEARANCE } from "../preferences/appearanceFields";
import { placed, sceneOf } from "./scene";

const ma = DEFAULT_APPEARANCE.screen;
const WIDE = 16 / 9;

describe("sceneOf", () => {
  it("fits the screen inside the padding and keeps its shape", () => {
    const { screen } = sceneOf("screen", ma, WIDE);
    expect(screen!.w / screen!.h).toBeCloseTo(WIDE);
    expect(screen!.y).toBeCloseTo(60);
    const tall = sceneOf("screen", ma, 0.75).screen!;
    expect(tall.w / tall.h).toBeCloseTo(0.75);
    expect(tall.h).toBeCloseTo(960);
  });

  it("puts the camera in the corner that was chosen", () => {
    const at = (cam_corner: typeof ma.cam_corner) => sceneOf("screen", { ...ma, cam_corner }, WIDE).cam!;
    expect(at("bottom_left").x).toBeCloseTo(at("top_left").x);
    expect(at("top_right").x).toBeGreaterThan(1920 / 2);
    expect(at("bottom_right").y).toBeGreaterThan(at("top_right").y);
  });

  it("rounds the camera by its shape", () => {
    const cam = (patch: Partial<typeof ma>) => sceneOf("screen", { ...ma, ...patch }, WIDE).cam!;
    expect(cam({}).radius).toBeCloseTo(cam({}).h / 2);
    expect(cam({ cam_shape: "rect" }).radius).toBe(0);
    expect(cam({ cam_aspect: "wide" }).w / cam({ cam_aspect: "wide" }).h).toBeCloseTo(WIDE);
  });

  it("leaves out what a layout does not show", () => {
    expect(sceneOf("screen_only", ma, WIDE).cam).toBeNull();
    expect(sceneOf("camera_only", ma, WIDE).screen).toBeNull();
    for (const mode of ["camera", "presenter"] as const) {
      const s = sceneOf(mode, DEFAULT_APPEARANCE[mode], WIDE);
      expect(s.screen && s.cam).toBeTruthy();
    }
  });

  it("gives its places as shares of the frame", () => {
    expect(placed({ x: 960, y: 540, w: 192, h: 108, radius: 54 })).toEqual({
      left: "50%",
      top: "50%",
      width: "10%",
      height: "10%",
      borderRadius: "5cqh",
    });
  });
});
