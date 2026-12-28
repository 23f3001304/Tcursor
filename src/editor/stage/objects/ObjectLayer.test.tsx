// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FilmObject } from "../../../shared/edit";
import type { Pick, Picking } from "../../hooks/input/usePicking";
import { NO_PICKING } from "../../shell/objectsFixture";
import type { MaskFrame } from "../mask/maskFrame";
import { ObjectLayer } from "./ObjectLayer";

const FRAME = {
  layout: { screen: [0, 0, 1, 1], radius: 0, cam: [0.8, 0.8, 0.2, 0.2, 0, 0, 0, 0, 0], canvas: [1000, 500] },
  cam: { cx: 0.5, cy: 0.5, scale: 1 },
} as unknown as MaskFrame;
const PICK: Pick = {
  ids: ["look1"],
  rest: false,
  id: null,
  name: "",
  draft: null,
  shape: null,
  busy: false,
  why: "",
};
const OBJECT = { id: "", name: "", of: "screen", at_ms: 1000, start_ms: 0, end_ms: 0 } as FilmObject;

let root: Root;
let box: HTMLDivElement;
const calls = { point: vi.fn(), box: vi.fn(), person: vi.fn() };
function show(pick: Partial<Pick>) {
  const picking: Picking = { ...NO_PICKING, ...calls, pick: { ...PICK, ...pick } };
  const more = { timeMs: 1000, tOut: 1000, dirtyRef: { current: false } };
  act(() => root.render(<ObjectLayer picking={picking} frame={FRAME} canvas={[1000, 500]} {...more} />));
  const layer = box.querySelector<HTMLElement>(".e-point")!;
  layer.getBoundingClientRect = () => ({ left: 0, top: 0, width: 500, height: 250 }) as DOMRect;
  return layer;
}
const send = (el: HTMLElement, type: string, x: number, y: number) =>
  act(
    () => void el.dispatchEvent(new MouseEvent(type, { bubbles: true, button: 0, clientX: x, clientY: y })),
  );

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  HTMLCanvasElement.prototype.getContext = () => null;
  Object.values(calls).forEach((f) => f.mockClear());
  box = document.body.appendChild(document.createElement("div"));
  root = createRoot(box);
});
afterEach(() => {
  act(() => root.unmount());
  box.remove();
});

describe("showing an object on the stage", () => {
  it("takes a click as a place on the recording", () => {
    const layer = show({});
    expect(layer.textContent).toContain("Click it, or drag a box around it");
    send(layer, "pointerdown", 100, 100);
    send(layer, "pointerup", 100, 100);
    expect(calls.point).toHaveBeenCalledWith([0.2, 0.4], true);
  });

  it("takes a drag as a box", () => {
    const layer = show({});
    send(layer, "pointerdown", 50, 50);
    send(layer, "pointermove", 100, 100);
    send(layer, "pointermove", 150, 125);
    expect(box.querySelector(".e-grab")).not.toBeNull();
    send(layer, "pointerup", 150, 125);
    const [rect] = calls.box.mock.calls[0] as [number[]];
    expect(rect.map((v) => +v.toFixed(3))).toEqual([0.1, 0.2, 0.2, 0.3]);
    expect(calls.point).not.toHaveBeenCalled();
  });

  it("takes a click on the webcam as the person, once", () => {
    const layer = show({});
    send(layer, "pointerdown", 450, 230);
    send(layer, "pointerup", 450, 230);
    expect(calls.person).toHaveBeenCalledTimes(1);
    show({ draft: { ...OBJECT, of: "cam", kind: "person" }, shape: null });
    send(layer, "pointerdown", 450, 230);
    send(layer, "pointerup", 450, 230);
    expect(calls.person).toHaveBeenCalledTimes(1);
  });

  it("does nothing when the pointer only moves over it", () => {
    const layer = show({});
    send(layer, "pointermove", 100, 100);
    send(layer, "pointerup", 100, 100);
    expect(calls.point).not.toHaveBeenCalled();
  });

  it("gives a box handles, and a shape the places it was clicked at", () => {
    show({ draft: { ...OBJECT, kind: "box", rect: [0.1, 0.1, 0.4, 0.4] } });
    expect(box.querySelectorAll(".e-grab > i")).toHaveLength(8);
    const points: FilmObject["points"] = [
      [0.2, 0.2, 1],
      [0.3, 0.3, 0],
    ];
    show({ draft: { ...OBJECT, kind: "thing", points } });
    expect(box.querySelectorAll(".e-grab")).toHaveLength(0);
    expect(box.querySelectorAll(".e-dot")).toHaveLength(2);
    expect(box.querySelectorAll(".e-dot.off")).toHaveLength(1);
  });
});
