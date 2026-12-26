// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import {
  button,
  choose,
  flip,
  fromPicker,
  key,
  lit,
  named,
  open,
  ops,
  press,
  setTime,
  useItemPage,
  ZOOM,
} from "../parts/itemFixture";
import { movementPatch } from "./movement";

useItemPage();
const Z2 = { ...ZOOM, id: "z2", start_ms: 5000, end_ms: 6000, scale: 1.5 };
const SPOT = { fixed: { x: 0.2, y: 0.8 } };

describe("the zoom page", () => {
  it("sets the amount", () => {
    open({ zooms: [ZOOM] }, ["z1"]);
    key("Amount", "End");
    expect(ops).toEqual([{ op: "update_zoom", id: "z1", scale: 4 }]);
  });

  it("writes a movement as a curve and two times, and nothing when it is already lit", () => {
    open({ zooms: [ZOOM] }, ["z1"]);
    expect(lit("Movement")).toEqual(["Smooth"]);
    choose("Movement", "Smooth");
    expect(ops).toEqual([]);
    choose("Movement", "Calm");
    expect(ops).toEqual([{ op: "update_zoom", id: "z1", ...movementPatch("calm") }]);
  });

  it("turns to one spot, and shows the picture inside the zoom", () => {
    const onSeek = vi.fn();
    open({ zooms: [ZOOM] }, ["z1"], { onSeek });
    expect(button("Aim on the picture")).toBeUndefined();
    choose("Look at", "One spot");
    expect(ops).toEqual([{ op: "update_zoom", id: "z1", target: { fixed: { x: 0.5, y: 0.5 } } }]);
    expect(onSeek).toHaveBeenCalledWith(2300);
  });

  it("aims on the picture, and stops aiming for the cursor", () => {
    const setAimOn = vi.fn();
    open({ zooms: [{ ...ZOOM, target: SPOT }] }, ["z1"], { setAimOn });
    press("Aim on the picture");
    expect(setAimOn).toHaveBeenLastCalledWith(true);
    choose("Look at", "Follow cursor");
    expect(setAimOn).toHaveBeenLastCalledWith(false);
  });

  it("cannot aim while the zoom is moved by hand", () => {
    open({ zooms: [{ ...ZOOM, target: SPOT }] }, ["z1"], { moveMode: true });
    expect(button("Aim on the picture")!.disabled).toBe(true);
  });

  it("makes every zoom like this one in a single step", () => {
    open({ zooms: [ZOOM, Z2] }, ["z1"]);
    press("Make all 2 like this");
    expect(ops).toEqual([{ op: "batch", ops: [{ op: "update_zoom", id: "z2", scale: 2.2 }] }]);
  });

  it("says so when they all match, and is not offered for a lone zoom", () => {
    open({ zooms: [ZOOM, { ...Z2, scale: 2.2 }] }, ["z1"]);
    expect(button("All 2 zooms match")!.disabled).toBe(true);
    open({ zooms: [ZOOM] }, ["z1"]);
    expect(button("Make all 1 like this")).toBeUndefined();
  });

  it("changes every picked zoom, and leaves out what belongs to one", () => {
    open({ zooms: [ZOOM, Z2] }, ["z1", "z2"]);
    key("Amount", "Home");
    expect(ops).toEqual([
      {
        op: "batch",
        ops: [
          { op: "update_zoom", id: "z1", scale: 1.1 },
          { op: "update_zoom", id: "z2", scale: 1.1 },
        ],
      },
    ]);
    expect(named("Start")).toBeNull();
    expect(button("Make all 2 like this")).toBeUndefined();
  });

  it("holds the zoom while typing", () => {
    open({ zooms: [ZOOM] }, ["z1"]);
    flip("Stay while I type");
    expect(ops).toEqual([{ op: "update_zoom", id: "z1", smart_typing: true }]);
  });

  it("picks what the camera does, only when there is a camera", () => {
    open({ zooms: [ZOOM] }, ["z1"]);
    expect(button("Camera as usual")).toBeUndefined();
    open({ zooms: [ZOOM] }, ["z1"], { hasWebcam: true });
    fromPicker("Camera while zoomed", "Camera hides");
    expect(ops).toEqual([{ op: "set_zoom_cam_action", id: "z1", action: "hide" }]);
  });

  it("keeps the times clear of the next zoom and 0.3 s apart", () => {
    open({ zooms: [ZOOM, Z2] }, ["z1"]);
    setTime("End", "0:08.0");
    setTime("Start", "0:09.0");
    expect(ops).toEqual([
      { op: "update_zoom", id: "z1", end_ms: 5000 },
      { op: "update_zoom", id: "z1", start_ms: 3300 },
    ]);
  });
});
