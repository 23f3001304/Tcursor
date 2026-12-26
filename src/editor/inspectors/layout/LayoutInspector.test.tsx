// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import type { LayoutSeg } from "../../../shared/edit";
import {
  button,
  choose,
  flip,
  lit,
  named,
  open,
  ops,
  press,
  PRESETS,
  setTime,
  text,
  useItemPage,
} from "../parts/itemFixture";
import { boxesFor, LAYOUT_PRESETS, pickedLayout } from "./layoutModel";

useItemPage();
const SEG: LayoutSeg = {
  id: "l1",
  start_ms: 0,
  end_ms: 4000,
  layout: "camera",
  transition_ms: 300,
  easing: "smooth",
  transition_out_ms: 0,
  easing_out: "smooth",
};
const own = { screen: { cx: 0.1, cy: 0.1, size: 0.3 }, cam: null };

describe("pickedLayout", () => {
  it("is the layout's own card until it is arranged by hand", () => {
    expect(pickedLayout(SEG, PRESETS)).toBe("camera");
    expect(pickedLayout({ ...SEG, arrangement: own }, PRESETS)).toBeNull();
  });

  it("stays lit for an arrangement that is the layout itself", () => {
    expect(pickedLayout({ ...SEG, arrangement: PRESETS.camera.arrangement }, PRESETS)).toBe("camera");
  });
});

it("draws a picture of every layout before the real places are known", () => {
  for (const { value } of LAYOUT_PRESETS) {
    const { screen, cam } = boxesFor(value, null);
    expect([!!screen, !!cam]).toEqual([value !== "camera_only", value !== "screen_only"]);
  }
});

describe("the layout page", () => {
  it("switches the layout and forgets what was arranged, in one step", () => {
    open({ layout: [SEG] }, ["l1"]);
    expect(lit("Layout")).toEqual(["Side by side"]);
    choose("Layout", "Presenter");
    expect(ops).toEqual([
      {
        op: "batch",
        ops: [
          { op: "update_layout_seg", id: "l1", layout: "presenter" },
          { op: "clear_arrangement", id: "l1" },
        ],
      },
    ]);
  });

  it("switches all the picked ones", () => {
    open({ layout: [SEG, { ...SEG, id: "l2", start_ms: 5000, end_ms: 6000 }] }, ["l1", "l2"]);
    choose("Layout", "Camera only");
    expect(ops[0]).toMatchObject({
      op: "batch",
      ops: [{ id: "l1" }, { id: "l1" }, { id: "l2" }, { id: "l2" }],
    });
    expect(button("By hand")).toBeUndefined();
  });

  it("starts arranging by hand, and says how while it is on", () => {
    const onArrange = vi.fn();
    open({ layout: [SEG] }, ["l1"], { onArrange });
    press("By hand");
    expect(onArrange).toHaveBeenCalled();
    open({ layout: [SEG] }, ["l1"], { arrangeOn: true });
    expect(button("By hand")).toBeUndefined();
    expect(text()).toContain("drag the screen or the camera");
  });

  it("hides the camera, but never the last of the two", () => {
    open({ layout: [SEG] }, ["l1"]);
    flip("Show the camera");
    expect(ops[0]).toMatchObject({ op: "set_arrangement", id: "l1", cam: null });
    open({ layout: [{ ...SEG, layout: "screen_only" }] }, ["l1"]);
    expect(named("Show the screen")!.querySelector<HTMLButtonElement>("[role=switch]")!.disabled).toBe(true);
  });

  it("writes its own times", () => {
    open({ layout: [SEG] }, ["l1"]);
    setTime("End", "0:05.0");
    expect(ops).toEqual([{ op: "update_layout_seg", id: "l1", end_ms: 5000 }]);
  });
});
