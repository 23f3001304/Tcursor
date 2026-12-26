import { describe, expect, it } from "vitest";
import type { LayoutSeg } from "../../../shared/edit";
import type { LayoutPresetDto, LayoutPresets, PanelRectDto, PreviewLayout } from "../../../shared/ipc";
import { layoutAt } from "./layoutTrack";

const CANVAS: [number, number] = [1920, 1080];
const LAYOUTS = ["screen", "camera", "presenter", "camera_only"];
const SMOOTH = 40;

const panel = (rect: PanelRectDto["rect"], alpha = 1): PanelRectDto => ({
  rect,
  radius: 0.01,
  alpha,
  ring_px: 0,
  ring_color: [0, 0, 0],
});
const preset = (screen: PanelRectDto, cam: PanelRectDto): LayoutPresetDto => ({
  screen,
  cam,
  arrangement: { screen: { cx: 0.5, cy: 0.5, size: 0.8 }, cam: { cx: 0.5, cy: 0.5, size: 0.2 } },
});
const INSET = panel([0.04, 0.04, 0.92, 0.92]);
const BUBBLE = panel([0.78, 0.66, 0.18, 0.3]);
const PRESETS: LayoutPresets = {
  screen: preset(INSET, BUBBLE),
  camera: preset(panel([0.7, 0.66, 0.26, 0.26]), panel([0.04, 0.04, 0.92, 0.92])),
  presenter: preset(panel([0.04, 0.2, 0.6, 0.6]), panel([0.68, 0.1, 0.28, 0.8])),
  screen_only: preset(INSET, panel([0.78, 0.66, 0.18, 0.3], 0)),
  camera_only: preset(panel([0.04, 0.04, 0.92, 0.92], 0), panel([0, 0, 1, 1])),
  segs: [],
  spans: [{ start_ms: 0, src: [0, 0, 1, 1], transition_ms: 350, fit: [1, 1] }],
  inset_w: 0.92,
};

const seg = (start_ms: number, end_ms: number, layout: string, tin = 600, tout = 600): LayoutSeg => ({
  id: `${layout}${start_ms}`,
  start_ms,
  end_ms,
  layout,
  transition_ms: tin,
  easing: "smooth",
  transition_out_ms: tout,
  easing_out: "smooth",
});

const at = (segs: LayoutSeg[], t: number) => layoutAt(segs, PRESETS, t, CANVAS)!;
const rectStep = (a: readonly number[] | null, b: readonly number[] | null) =>
  !a || !b ? 0 : Math.max(...[1920, 1080, 1920, 1080].map((size, i) => Math.abs(a[i] - b[i]) * size));
const delta = (a: PreviewLayout, b: PreviewLayout) =>
  Math.max(
    rectStep(a.screen, b.screen),
    rectStep(a.cam, b.cam),
    Math.abs(a.screenAlpha! - b.screenAlpha!) * 1000,
    Math.abs(a.camAlpha! - b.camAlpha!) * 1000,
  );

function worstStep(segs: LayoutSeg[], to: number): { step: number; ms: number } {
  let worst = { step: 0, ms: 0 };
  let before = at(segs, 0);
  for (let ms = 1; ms < to; ms++) {
    const now = at(segs, ms);
    const step = delta(before, now);
    if (step > worst.step) worst = { step, ms };
    before = now;
  }
  return worst;
}

describe("a short layout on a longer one", () => {
  const long = seg(1000, 6000, "camera");
  it.each<[string, LayoutSeg[]]>([
    ["in the middle", [seg(3000, 4500, "presenter")]],
    ["during the long one's entry", [seg(1200, 1500, "presenter")]],
    ["starting inside the entry", [seg(1300, 4000, "presenter")]],
    ["starting with it", [seg(1000, 1400, "presenter")]],
    ["during its exit", [seg(5500, 5800, "presenter")]],
    ["ending inside the exit", [seg(4000, 5700, "presenter")]],
    ["ending with it", [seg(5600, 6000, "presenter")]],
    ["back to back", [seg(2000, 3000, "presenter"), seg(3000, 4000, "camera_only")]],
    ["outliving it", [seg(5700, 7000, "presenter")]],
  ])("never jumps into or out of it: %s", (_, over) => {
    const { step, ms } = worstStep([long, ...over], 8000);
    expect(step, `at ${ms} ms`).toBeLessThan(SMOOTH);
  });

  it("does not bring the old layout back when the long one was never seen starting", () => {
    const shown = at([long, seg(1000, 1400, "presenter")], 1400);
    expect(shown.screen).toEqual(PRESETS.camera.screen.rect);
    expect(shown.cam?.slice(0, 4)).toEqual(PRESETS.camera.cam.rect);
  });
});

describe("any pile of layouts", () => {
  it("moves without a jump", () => {
    let x = 0x2545f491;
    const next = (n: number) => {
      x = (x ^ (x << 13)) >>> 0;
      x = (x ^ (x >>> 17)) >>> 0;
      x = (x ^ (x << 5)) >>> 0;
      return x % n;
    };
    for (let round = 0; round < 60; round++) {
      const segs = Array.from({ length: 4 }, () => {
        const start = next(30) * 100;
        return seg(start, start + 300 + next(20) * 100, LAYOUTS[next(4)]);
      });
      const { step, ms } = worstStep(segs, 5400);
      const pile = segs.map((s) => `${s.layout} ${s.start_ms}-${s.end_ms}`).join(", ");
      expect(step, `at ${ms} ms in ${pile}`).toBeLessThan(SMOOTH);
    }
  });

  it("always ends, with hard cuts and long exits chained", () => {
    const segs = [
      seg(0, 1000, "camera", 0, 600),
      seg(700, 3000, "presenter", 2000, 0),
      seg(1000, 1500, "camera_only", 0, 500),
    ];
    for (let ms = 0; ms < 3200; ms++) expect(at(segs, ms)).not.toBeNull();
  });
});
