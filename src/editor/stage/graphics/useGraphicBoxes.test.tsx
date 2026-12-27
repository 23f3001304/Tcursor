// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { stored } from "../../../shared/art/art.fixture";
import type { Look } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import type { MaskFrame } from "../mask/maskFrame";
import type { GraphicBox } from "./heldGraphic";
import { useGraphicBoxes } from "./useGraphicBoxes";

const area = vi.fn(async () => [0.1, 0.2, 0.5, 0.6] as [number, number, number, number]);
vi.mock("../../../shared/ipc/graphics", async (all) => ({
  ...(await all<object>()),
  graphicArea: (...a: unknown[]) => area(...(a as [])),
}));

const frame = { layout: null, cam: { scale: 1, cx: 0.5, cy: 0.5 } } as unknown as MaskFrame;
let boxes: GraphicBox[];
let root: Root, at: HTMLDivElement;
function Probe({ looks, t }: { looks: Look[]; t: number }) {
  boxes = useGraphicBoxes(looks, frame, 1000, 500, t);
  return null;
}
const show = (looks: Look[], t = 2000) => act(async () => root.render(<Probe looks={looks} t={t} />));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  area.mockClear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

const bars = look("g", "graphic", 1000, 5000, { art: stored("bars") });

it("has the room of every graphic of this moment", async () => {
  await show([bars, look("later", "graphic", 6000, 9000, { art: stored("line") })]);
  expect(boxes).toMatchObject([{ id: "g", area: [0.1, 0.2, 0.5, 0.6], page: [1000, 500] }]);
  await show([bars], 5000);
  expect(boxes).toEqual([]);
});

it("asks the engine again when the drawing changes, not when it is moved", async () => {
  await show([bars]);
  await show([{ ...bars, stand: { at: [0.2, 0] } }]);
  expect(area).toHaveBeenCalledTimes(1);
  expect(boxes[0].stand).toEqual({ at: [0.2, 0] });
  await show([{ ...bars, art: stored("bars", { style: "swiss" }) }]);
  expect(area).toHaveBeenCalledTimes(2);
});
