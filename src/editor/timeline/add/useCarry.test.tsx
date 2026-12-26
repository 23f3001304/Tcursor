// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Engine } from "../engine/Engine";
import { thingOf } from "../model/things";
import { useCarry } from "./useCarry";

const SPOT = { s: 1000, e: 4000, row: 0 };
const landIt = vi.fn(() => SPOT as typeof SPOT | null);
vi.mock("../engine/pointer/carry", () => ({ carryOver: () => true, landIt: () => landIt() }));

let root: Root, at: HTMLDivElement;
const land = vi.fn();
const click = vi.fn();

function Card() {
  const carry = useCarry({} as Engine, land);
  return (
    <button type="button" onClick={click} {...carry.bind(thingOf("zoom"))}>
      Zoom
    </button>
  );
}
const card = () => at.querySelector("button")!;
const fire = (type: string, x: number) =>
  act(() => {
    const e = new MouseEvent(type, { bubbles: true, clientX: x, clientY: 0 });
    card().dispatchEvent(Object.assign(e, { pointerId: 1 }));
  });
const letGo = (x: number) => (fire("pointerup", x), fire("click", x));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  HTMLElement.prototype.setPointerCapture = () => {};
  vi.clearAllMocks();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  act(() => root.render(<Card />));
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("adds a dropped card once: the click that ends the drag does not add it again", () => {
  fire("pointerdown", 0);
  fire("pointermove", 200);
  letGo(200);
  expect(land).toHaveBeenCalledTimes(1);
  expect(click).not.toHaveBeenCalled();
});

it("still takes a plain click, also right after a drag", () => {
  fire("pointerdown", 0);
  fire("pointermove", 200);
  letGo(200);
  fire("pointerdown", 0);
  letGo(1);
  expect(click).toHaveBeenCalledTimes(1);
  expect(land).toHaveBeenCalledTimes(1);
});

it("adds nothing when it is let go off the timeline", () => {
  landIt.mockReturnValueOnce(null);
  fire("pointerdown", 0);
  fire("pointermove", 200);
  letGo(200);
  expect(land).not.toHaveBeenCalled();
  expect(click).not.toHaveBeenCalled();
});

it("lets go of it on Escape", () => {
  fire("pointerdown", 0);
  fire("pointermove", 200);
  act(() => void window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
  letGo(200);
  expect(land).not.toHaveBeenCalled();
  expect(click).not.toHaveBeenCalled();
});
