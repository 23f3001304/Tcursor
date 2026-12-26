import { describe, expect, it } from "vitest";
import type { Zoom } from "../../../shared/edit";
import { presetOf } from "../../motion/presets";
import { MOVEMENTS, movementOf, movementPatch, movementPath } from "./movement";
import {
  CAMERA_ACTIONS,
  cameraActionId,
  matchOps,
  targetForMode,
  targetMode,
  zoomGraphInput,
  zoomScopedSeekMs,
} from "./zoomModel";

const zoom = (over: Partial<Zoom> = {}): Zoom => ({
  id: "z1",
  start_ms: 1000,
  end_ms: 3600,
  target: "cursor",
  scale: 2.2,
  easing: "smooth",
  easing_out: "smooth",
  zoom_in_ms: 350,
  zoom_out_ms: 450,
  layer: 0,
  ...over,
});
const spot = (x: number, y: number) => ({ fixed: { x, y } });

describe("what a zoom looks at", () => {
  it("is the cursor or one spot", () => {
    expect(targetMode("cursor")).toBe("cursor");
    expect(targetMode(spot(0.1, 0.9))).toBe("spot");
  });

  it("keeps the spot that was aimed at when One spot is picked again", () => {
    expect(targetForMode("spot", spot(0.2, 0.8))).toEqual(spot(0.2, 0.8));
  });

  it("starts in the middle of the picture, and forgets the spot for the cursor", () => {
    expect(targetForMode("spot", "cursor")).toEqual(spot(0.5, 0.5));
    expect(targetForMode("cursor", spot(0.2, 0.8))).toBe("cursor");
  });
});

describe("the camera while zoomed", () => {
  it("offers the usual, stay, shrink and hide", () => {
    expect(CAMERA_ACTIONS.map((a) => a.value)).toEqual([null, "stay", { shrink: { to: 0.62 } }, "hide"]);
  });

  it("reads nothing set as the usual, and any shrink as shrink", () => {
    expect([null, undefined].map(cameraActionId)).toEqual(["usual", "usual"]);
    expect(cameraActionId("hide")).toBe("hide");
    expect(cameraActionId({ shrink: { to: 0.4 } })).toBe("shrink");
  });
});

describe("zoomScopedSeekMs", () => {
  it("stays put anywhere inside the zoom, both ends included", () => {
    expect([1000, 1500, 2000].map((t) => zoomScopedSeekMs(t, 1000, 2000))).toEqual([null, null, null]);
  });

  it("goes to the middle from outside, on a whole millisecond", () => {
    expect(zoomScopedSeekMs(0, 1000, 2001)).toBe(1501);
    expect(zoomScopedSeekMs(5000, 1000, 2000)).toBe(1500);
  });
});

describe("movements", () => {
  it("light up right after they are picked", () => {
    for (const m of MOVEMENTS) expect(movementOf(zoom(movementPatch(m.value)))).toBe(m.value);
  });

  it("write a curve for both ends and both times", () => {
    const calm = movementPatch("calm");
    expect(presetOf(calm.easing!, calm.easing_out)).toBe("cinematic");
    expect([calm.zoom_in_ms, calm.zoom_out_ms]).toEqual([900, 1100]);
  });

  it("stay lit for a small change of time, not for a big one or for another curve", () => {
    expect(movementOf(zoom({ zoom_in_ms: 500, zoom_out_ms: 600 }))).toBe("smooth");
    expect(movementOf(zoom({ zoom_in_ms: 1500 }))).toBeNull();
    expect(movementOf(zoom({ easing: "spring(140,7,1)", easing_out: "spring(140,7,1)" }))).toBeNull();
  });

  it("draw a quicker rise for a quicker movement", () => {
    const top = (i: number) => Number(/([\d.]+) 8\.0/.exec(movementPath(MOVEMENTS[i]))![1]);
    expect(top(2)).toBeLessThan(top(1));
    expect(top(1)).toBeLessThan(top(0));
  });
});

describe("matchOps", () => {
  it("leaves the zoom itself and the ones that already match alone", () => {
    expect(matchOps(zoom(), [zoom(), zoom({ id: "z2", start_ms: 9000, end_ms: 9900 })])).toEqual([]);
  });

  it("sends only what differs, and never a time or a layer", () => {
    const other = zoom({ id: "z2", scale: 1.5, start_ms: 9000, end_ms: 9900, layer: 1, cam_action: "hide" });
    expect(matchOps(zoom(), [zoom(), other])).toEqual([
      { op: "update_zoom", id: "z2", scale: 2.2 },
      { op: "set_zoom_cam_action", id: "z2", action: null },
    ]);
  });

  it("keeps each zoom's own spot unless this one follows the cursor", () => {
    const fixed = zoom({ id: "z2", target: spot(0.1, 0.1) });
    expect(matchOps(zoom({ target: spot(0.9, 0.9) }), [fixed])).toEqual([]);
    expect(matchOps(zoom(), [fixed])).toEqual([{ op: "update_zoom", id: "z2", target: "cursor" }]);
  });
});

it("zoomGraphInput finds the zooms on either side", () => {
  const before = zoom({ id: "a", start_ms: 0, end_ms: 800 });
  const after = zoom({ id: "b", start_ms: 4000, end_ms: 5000 });
  const g = zoomGraphInput(zoom(), [after, before, zoom()]);
  expect([g.prev?.endMs, g.next?.startMs]).toEqual([800, 4000]);
});
