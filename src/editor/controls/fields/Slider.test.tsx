// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Slider } from "./Slider";

const wide = (px: number) => ({ configurable: true, get: () => px });

describe("the grip of a slider", () => {
  afterEach(() => vi.restoreAllMocks());

  it("is there as soon as the slider is", async () => {
    (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    Object.defineProperty(HTMLElement.prototype, "clientWidth", wide(300));
    Object.defineProperty(HTMLElement.prototype, "offsetWidth", wide(40));
    const host = document.createElement("div");
    const root = createRoot(host);
    act(() => root.render(<Slider label="Speed" value={0.5} min={0} max={1} onChange={() => {}} />));
    await act(() => new Promise((r) => setTimeout(r, 60)));
    expect(host.querySelector<HTMLElement>(".e-slide-track b")!.style.opacity).toBe("1");
    act(() => root.unmount());
  });

  it("goes back to the usual value with a double click, where there is one", () => {
    const [host, moved] = [document.createElement("div"), vi.fn()];
    const root = createRoot(host);
    const show = (value: number, usual?: number) =>
      act(() =>
        root.render(<Slider label="Halo" value={value} usual={usual} min={0} max={1} onChange={moved} />),
      );
    const twice = () =>
      act(() => {
        host.querySelector('[role="slider"]')!.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
      });
    show(0.8, 0.5);
    twice();
    expect(moved).toHaveBeenCalledWith(0.5);
    show(0.8);
    twice();
    expect(moved).toHaveBeenCalledTimes(1);
    act(() => root.unmount());
  });
});
