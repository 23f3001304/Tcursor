// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import type { LayoutSeg } from "../../../shared/edit";
import type { LayoutPresetDto } from "../../../shared/ipc";
import { identityMap } from "../../../shared/math/remap";
import type { CompositeLoopRefs } from "./compositeLoopRefs";

const drawn: string[] = [];
const layer = (name: string, back?: unknown) => () => (drawn.push(name), back);
vi.mock("../../stage/canvas/previewCanvas", () => ({ drawPreview: layer("picture", {}) }));
vi.mock("../../stage/mask/maskDraw", () => ({ drawMasks: layer("highlights") }));
vi.mock("../../stage/grade/gradePass", () => ({ gradeCanvas: layer("grade") }));
vi.mock("../../stage/fx/overlayDraw", () => ({ drawOverlays: layer("effects and words") }));
vi.mock("../../stage/canvas/cursorLayer", () => ({ drawCursorLayer: layer("pointer") }));

const { drawCompositeFrame, newFrameScratch, viewAt } = await import("./compositeFrame");

const panel = (x: number, size: number): LayoutPresetDto["screen"] => ({
  rect: [x, 0.1, size, size],
  radius: 0,
  alpha: 1,
  ring_px: 0,
  ring_color: [0, 0, 0],
});
const preset = (x: number) => ({ screen: panel(x, 0.6), cam: panel(x + 0.6, 0.2) });
const seg: LayoutSeg = {
  id: "l0",
  start_ms: 1000,
  end_ms: 9000,
  layout: "presenter",
  transition_ms: 2000,
  easing: "smooth",
  transition_out_ms: 0,
  easing_out: "smooth",
};
const at = <T>(current: T) => ({ current });
const refs = (arranged: LayoutSeg | null) =>
  ({
    trackRef: at([{ t: 0, scale: 2, cx: 0.3, cy: 0.3, curx: 0.5, cury: 0.5 }]),
    layoutRef: at(null),
    layoutSegsRef: at([seg]),
    layoutPresetsRef: at({ screen: preset(0), presenter: preset(0.2), segs: [], spans: [] }),
    cameraMovesRef: at([{ id: "k0", t_ms: 0, x: 0.9, y: 0.9, size: 0.1, easing: "smooth" }]),
    dragPoseRef: at({ x: 0.5, y: 0.5, size: 0.4 }),
    mapRef: at(identityMap(20_000)),
    zoomsRef: at([]),
    zoomSettingsRef: at({ on_action: "none", action_scale: 1, action_amount: 0 }),
    arrangeSegRef: at(arranged),
  }) as unknown as CompositeLoopRefs;

it("draws in the order of the export, or only the picture the engine has for it", () => {
  const all = {
    ...refs(null),
    spritesRef: at({}),
    cursorRef: at({ tilt: 0 }),
    kindsRef: at([]),
    trailRef: at([]),
    dissolvesRef: at([]),
    motionEasingRef: at("smooth"),
    screenBRef: at(null),
    effectsRef: at([]),
    webcamRef: at(null),
    bgRef: at(null),
    clickfxRef: at({ spotlight_dim: 0 }),
    lightRef: at({ window: 1, camera: 1 }),
    gradeRef: at(null),
    clicksRef: at([]),
    pictureRef: at(() => null),
  } as unknown as CompositeLoopRefs;
  const c = document.createElement("canvas");
  drawCompositeFrame(
    null as never,
    c,
    document.createElement("video"),
    all,
    newFrameScratch(),
    true,
    1500,
    1500,
    16,
  );
  expect(drawn).toEqual(["picture", "highlights", "grade", "effects and words", "pointer"]);

  drawn.length = 0;
  const engine = document.createElement("canvas");
  const drawImage = vi.fn();
  const whole = { ...all, pictureRef: at(() => engine) };
  const ctx = { drawImage } as unknown as CanvasRenderingContext2D;
  drawCompositeFrame(ctx, c, document.createElement("video"), whole, newFrameScratch(), true, 1500, 1500, 16);
  expect(drawn).toEqual([]);
  expect(drawImage).toHaveBeenCalledExactlyOnceWith(engine, 0, 0, c.width, c.height);
});

describe("viewAt", () => {
  it("shows an arranged layout exactly where its handles are: no zoom, transition or camera move", () => {
    const { cam, layout } = viewAt(refs(seg), 1500, 1280, 720);
    expect([cam.scale, cam.cx, cam.cy]).toEqual([1, 0.5, 0.5]);
    expect(layout?.screen).toEqual([0.2, 0.1, 0.6, 0.6]);
    expect(layout?.cam?.slice(0, 4)).toEqual([0.8, 0.1, 0.2, 0.2]);
  });

  it("goes back to the zoom, the transition and the camera move afterwards", () => {
    const { cam, layout } = viewAt(refs(null), 1500, 1280, 720);
    expect(cam.scale).toBe(2);
    expect(layout?.screen[0]).toBeLessThan(0.2);
    expect(layout?.cam?.[0]).not.toBeCloseTo(0.8, 3);
  });
});
