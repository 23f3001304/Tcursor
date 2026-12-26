// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import type { CameraMove } from "../../../shared/edit";
import { KF_BLEND_MS } from "../../stage/camera/cameraMoves";
import { choose, fromPicker, key, lit, named, open, ops, setTime, useItemPage } from "../parts/itemFixture";
import { camGraphInput } from "./cameraMoveModel";

useItemPage();
const MOVE: CameraMove = {
  id: "m1",
  t_ms: 3000,
  x: 0.5,
  y: 0.5,
  size: 0.3,
  easing: "smooth",
  shape: "layout",
  roundness: 0.12,
};

describe("camGraphInput", () => {
  it("runs from the move before, or from the usual blend for the first one", () => {
    expect(camGraphInput(MOVE, [MOVE, { ...MOVE, id: "m0", t_ms: 1000 }]).startMs).toBe(1000);
    expect(camGraphInput(MOVE, [MOVE]).startMs).toBe(3000 - KF_BLEND_MS);
  });
});

describe("the camera move page", () => {
  it("sets the size and the place", () => {
    open({ camera_moves: [MOVE] }, ["m1"]);
    key("Across", "End");
    key("Down", "Home");
    expect(ops).toEqual([
      { op: "update_camera_move", id: "m1", x: 1 },
      { op: "update_camera_move", id: "m1", y: 0 },
    ]);
  });

  it("picks a shape, and shows corners only for the rounded one", () => {
    open({ camera_moves: [MOVE] }, ["m1"]);
    expect(lit("Shape")).toEqual(["Same"]);
    expect(named("Corners")).toBeNull();
    choose("Shape", "Round");
    expect(ops).toEqual([{ op: "update_camera_move", id: "m1", shape: "rounded" }]);
    open({ camera_moves: [{ ...MOVE, shape: "rounded" }] }, ["m1"]);
    expect(named("Corners")).not.toBeNull();
  });

  it("takes a curve without a way out, because a move has none", () => {
    open({ camera_moves: [MOVE] }, ["m1"]);
    fromPicker("Motion preset", "Bouncy");
    expect(ops).toEqual([{ op: "update_camera_move", id: "m1", easing: "spring(140,7,1)" }]);
  });

  it("keeps its time inside the recording", () => {
    open({ camera_moves: [MOVE] }, ["m1"]);
    setTime("Gets there at", "9:00.0");
    expect(ops).toEqual([{ op: "update_camera_move", id: "m1", t_ms: 10_000 }]);
  });

  it("gives several moves one size, not one place or time", () => {
    open({ camera_moves: [MOVE, { ...MOVE, id: "m2", t_ms: 6000 }] }, ["m1", "m2"]);
    expect([named("Across"), named("Down"), named("Gets there at")]).toEqual([null, null, null]);
    key("Size", "End");
    expect(ops[0]).toMatchObject({
      op: "batch",
      ops: [
        { id: "m1", size: 1 },
        { id: "m2", size: 1 },
      ],
    });
  });
});
