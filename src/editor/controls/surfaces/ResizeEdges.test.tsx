// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";

let answer: (scale: number) => void;
const setSize = vi.fn(async () => {});
vi.mock("@tauri-apps/api/window", () => ({
  LogicalSize: class {},
  LogicalPosition: class {},
  getCurrentWindow: () => ({
    scaleFactor: () => new Promise<number>((r) => (answer = r)),
    outerPosition: async () => ({ x: 0, y: 0 }),
    outerSize: async () => ({ width: 1200, height: 800 }),
    setSize,
    setPosition: async () => {},
  }),
}));
const { ResizeEdges } = await import("./ResizeEdges");

it("does not resize the window after the button was let go before the window answered", async () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.stubGlobal("requestAnimationFrame", (run: () => void) => (run(), 0));
  const at = document.body.appendChild(document.createElement("div"));
  const root = createRoot(at);
  act(() => root.render(<ResizeEdges />));
  const edge = at.querySelector(".e-rz-e")!;
  edge.setPointerCapture = edge.releasePointerCapture = () => {};
  const send = (type: string, screenX: number) =>
    act(async () => void edge.dispatchEvent(new MouseEvent(type, { bubbles: true, screenX })));
  await send("pointerdown", 100);
  await send("pointerup", 100);
  await act(async () => answer(1));
  await send("pointermove", 180);
  expect(setSize).not.toHaveBeenCalled();
  await send("pointerdown", 100);
  await act(async () => answer(1));
  await send("pointermove", 180);
  expect(setSize).toHaveBeenCalled();
  act(() => root.unmount());
});
