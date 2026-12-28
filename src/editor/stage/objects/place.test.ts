import { describe, expect, it } from "vitest";
import type { MaskFrame } from "../mask/maskFrame";
import { litAt } from "./light";
import { boxBetween, camPanel, camPlace, screenPlace, shareAt } from "./place";

const frame = (scale: number): MaskFrame =>
  ({
    layout: {
      screen: [0.1, 0.1, 0.8, 0.8],
      radius: 0,
      cam: [0.7, 0.6, 0.2, 0.3, 0.01, 0, 0, 0, 0],
      canvas: [1000, 500],
    },
    cam: { cx: 0.5, cy: 0.5, scale },
  }) as unknown as MaskFrame;

describe("where the recording lies on the stage", () => {
  it("is its window, and larger when the camera is closer", () => {
    expect(screenPlace(frame(1), 1000, 500).map(Math.round)).toEqual([100, 50, 800, 400]);
    expect(screenPlace(frame(2), 1000, 500).map(Math.round)).toEqual([-300, -150, 1600, 800]);
  });

  it("is the panel for the webcam, which fills it and loses its sides", () => {
    const panel = camPanel(frame(1), 1000, 500)!;
    expect(panel.box.map(Math.round)).toEqual([700, 300, 200, 150]);
    expect(camPlace(panel.box, [1280, 720]).map(Math.round)).toEqual([667, 300, 267, 150]);
  });

  it("gives a place on it as shares", () => {
    expect(shareAt([100, 50, 800, 400], [500, 250])).toEqual([0.5, 0.5]);
  });
});

describe("a box that is drawn", () => {
  const place: [number, number, number, number] = [100, 50, 800, 400];
  it("can be pulled in any direction and ends at the side of the recording", () => {
    expect(boxBetween(place, [500, 250], [300, 150])).toEqual([0.25, 0.25, 0.25, 0.25]);
    expect(boxBetween(place, [500, 250], [1000, 600])).toEqual([0.5, 0.5, 0.5, 0.5]);
  });

  it("is nothing beside the recording", () => {
    expect(boxBetween(place, [0, 0], [90, 40])).toBeNull();
  });
});

describe("a click on a shape", () => {
  it("knows whether it is lit there", () => {
    const shape = { size: [2, 2] as [number, number], alpha: new Uint8ClampedArray([0, 255, 0, 40]) };
    expect(litAt(shape, [0.9, 0.1])).toBe(true);
    expect(litAt(shape, [0.1, 0.1])).toBe(false);
    expect(litAt(shape, [1, 1])).toBe(false);
  });
});
