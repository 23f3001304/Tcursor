import { expect, it } from "vitest";
import type { Box } from "../engine/view/bounds";
import { quickSpot } from "./quickSpot";

const VIEW = { w: 1200, h: 300 };
const BAR = { w: 200, h: 36 };
const box = (l: number, r: number, t: number): Box => ({ l, r, t, b: t + 24 });
const pick = box(400, 600, 150);

it("sits above the block, in the middle of it", () => {
  expect(quickSpot(pick, BAR, [], VIEW, null)).toEqual({ x: 400, y: 108, side: "up" });
});

it("goes under the block when it would hide the one on the row above", () => {
  expect(quickSpot(pick, BAR, [box(420, 640, 124)], VIEW, null)).toMatchObject({ y: 180, side: "down" });
  expect(quickSpot(pick, BAR, [box(700, 900, 124)], VIEW, null).side).toBe("up");
});

it("goes beside the block when both rows are taken", () => {
  const both = [box(420, 580, 124), box(420, 580, 176)];
  expect(quickSpot(pick, BAR, both, VIEW, null)).toEqual({ x: 606, y: 144, side: "right" });
});

it("stays inside the timeline", () => {
  const low = box(0, 40, 270);
  expect(quickSpot(low, BAR, [box(0, 40, 244)], VIEW, null)).toMatchObject({ x: 46, side: "right" });
  const wide = box(0, 1200, 150);
  expect(quickSpot(wide, BAR, [], VIEW, null).side).toBe("up");
});

it("does not jump back while the place it has is as good as any", () => {
  expect(quickSpot(pick, BAR, [], VIEW, "down").side).toBe("down");
  expect(quickSpot(pick, BAR, [box(420, 640, 176)], VIEW, "down").side).toBe("up");
});

it("says where it really is when it fits nowhere", () => {
  const tiny = { w: 150, h: 40 };
  const got = quickSpot(box(0, 150, 10), BAR, [], tiny, "left");
  expect(got).toEqual(quickSpot(box(0, 150, 10), BAR, [], tiny, null));
  expect(got.side).toBe("up");
});
