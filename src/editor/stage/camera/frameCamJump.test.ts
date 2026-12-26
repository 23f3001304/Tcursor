import { describe, expect, it } from "vitest";
import type { CameraMove, CamZoomAction, Zoom } from "../../../shared/edit";
import type { PreviewLayout } from "../../../shared/ipc";
import type { ZoomSettings } from "../../../hud/settings/settings";
import { frameCamLayout } from "./frameCam";

const [OW, OH] = [1920, 1080];
const SCREEN: PreviewLayout = {
  screen: [0.04, 0.04, 0.92, 0.92],
  radius: 0.01,
  cam: [0.82, 0.7, 0.14, 0.249, 0.07, 0.002, 255, 255, 255],
  canvas: [OW, OH],
  screenAlpha: 1,
  camAlpha: 1,
};
const CAMERA: PreviewLayout = {
  ...SCREEN,
  screen: [0.04, 0.66, 0.276, 0.276],
  cam: [0.22, 0, 0.5625, 1, 0.28, 0.002, 255, 255, 255],
};
const HALF = { camera_shrink: true, camera_shrink_min: 0.5, target_scale: 2.2 } as ZoomSettings;

const zoomed = (start: number, end: number, scale: number, layer: number, act?: CamZoomAction): Zoom => ({
  id: `z${start}`,
  start_ms: start,
  end_ms: end,
  target: "cursor",
  scale,
  easing: "smooth",
  zoom_in_ms: 350,
  zoom_out_ms: 450,
  layer,
  cam_action: act,
});

type Ramp = [from: number, to: number, a: number, b: number];
function scaleAt(ramps: Ramp[], t: number): number {
  let scale = 1;
  for (const [from, to, a, b] of ramps) {
    if (t < from) break;
    const p = Math.min(1, (t - from) / (to - from));
    scale = a + (b - a) * p * p * (3 - 2 * p);
  }
  return scale;
}

function track(zooms: Zoom[], ramps: Ramp[], moves: CameraMove[] = []) {
  return Array.from({ length: 600 }, (_, j) => {
    const t = Math.floor((j * 1000) / 60);
    const l = frameCamLayout(SCREEN, t, scaleAt(ramps, t), moves, null, zooms, HALF, OW, OH)!;
    return { w: l.cam![2] * OW, h: l.cam![3] * OH, alpha: l.camAlpha! };
  });
}

function expectSmooth(panels: ReturnType<typeof track>) {
  for (let j = 1; j < panels.length; j++) {
    const [a, b] = [panels[j - 1], panels[j]];
    const at = `at ${Math.floor((j * 1000) / 60)} ms`;
    expect(Math.abs(a.w - b.w), `the webcam jumps ${at}`).toBeLessThan(16);
    expect(Math.abs(a.alpha - b.alpha), `the webcam pops ${at}`).toBeLessThan(0.12);
  }
}

describe("a zoom on top of another", () => {
  it("never pops the webcam when it is deeper", () => {
    const zooms = [zoomed(1000, 8000, 1.5, 0), zoomed(3000, 5000, 3, 1)];
    const ramps: Ramp[] = [
      [1000, 1350, 1, 1.5],
      [3000, 3350, 1.5, 3],
      [4550, 5000, 3, 1],
      [5000, 5350, 1, 1.5],
      [7550, 8000, 1.5, 1],
    ];
    expectSmooth(track(zooms, ramps));
  });

  it("fades the webcam in and out when one hides it and the other does not", () => {
    const zooms = [zoomed(1000, 8000, 2, 0, "hide"), zoomed(3000, 5000, 2, 1, "stay")];
    const ramps: Ramp[] = [
      [1000, 1350, 1, 2],
      [4550, 5000, 2, 1],
      [5000, 5350, 1, 2],
      [7550, 8000, 2, 1],
    ];
    const both = track(zooms, ramps);
    expectSmooth(both);
    expect(both[150].alpha).toBeLessThan(0.01);
    expect(both[250].alpha).toBeGreaterThan(0.99);
    expect(both[400].alpha).toBeLessThan(0.01);
  });
});

it.each<[string, CamZoomAction | undefined]>([
  ["shrinks", undefined],
  ["hides", "hide"],
])("a moved webcam is picked up and put down where a zoom that %s it has it", (_, act) => {
  const move: CameraMove = {
    id: "m0",
    t_ms: 4000,
    x: 0.8,
    y: 0.2,
    size: 0.2,
    easing: "smooth",
    shape: "layout",
    roundness: 0.2,
  };
  const ramps: Ramp[] = [
    [1000, 1350, 1, 2],
    [7550, 8000, 2, 1],
  ];
  const panels = track([zoomed(1000, 8000, 2, 0, act)], ramps, [move]);
  expectSmooth(panels);
  expect(panels[240].alpha).toBeCloseTo(1, 3);
  expect(panels[240].h).toBeCloseTo(216, 0);
});

it("a webcam growing past the screen lets go of the zoom gradually", () => {
  const mix = (a: number, b: number, f: number) => a + (b - a) * f;
  const widths = Array.from({ length: 61 }, (_, i) => {
    const f = i / 60;
    const base: PreviewLayout = {
      ...SCREEN,
      screen: SCREEN.screen.map((v, k) => mix(v, CAMERA.screen[k], f)) as PreviewLayout["screen"],
      cam: SCREEN.cam!.map((v, k) => mix(v, CAMERA.cam![k], f)) as PreviewLayout["cam"],
    };
    return frameCamLayout(base, 4000, 2, [], null, [zoomed(0, 9000, 2, 0)], HALF, OW, OH)!.cam![2] * OW;
  });
  widths.slice(1).forEach((w, i) => expect(Math.abs(w - widths[i]), `step ${i}`).toBeLessThan(120));
  expect(widths[0]).toBeCloseTo(SCREEN.cam![2] * OW * 0.5, 6);
  expect(widths[60]).toBeCloseTo(CAMERA.cam![2] * OW, 6);
});
