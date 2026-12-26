// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { SourceSheet } from "./SourceSheet";

const base: Parameters<typeof SourceSheet>[0] = {
  view: "rows",
  onView: vi.fn(),
  targets: [
    { id: "d1", label: "Built-in (2560x1600, Primary)" },
    { id: "d2", label: "DELL U2720Q (3840x2160)" },
  ],
  screenId: "d1",
  onScreen: vi.fn(),
  camera: { options: [{ id: "c1", label: "Link 2C" }], value: "c1", onPick: vi.fn() },
  camNote: "Link 2C",
  mic: {
    options: [
      { id: "m1", label: "Realtek" },
      { id: "m2", label: "Yeti X" },
    ],
    value: "m1",
    onPick: vi.fn(),
  },
  micNote: "Realtek",
};

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.clearAllMocks();
});
const render = (p: Partial<typeof base> = {}) => act(() => root.render(<SourceSheet {...base} {...p} />));
const rows = () => [...host.querySelectorAll<HTMLElement>(".h-row")];
const options = () => [...host.querySelectorAll<HTMLButtonElement>('[role="option"]')];

describe("SourceSheet", () => {
  it("is the three sources as rows, each with what is in use", () => {
    render();
    expect(rows().map((r) => r.querySelector("small")!.textContent)).toEqual([
      "2560 by 1600",
      "Link 2C",
      "Realtek",
    ]);
    act(() => rows()[2].querySelector("button")!.click());
    expect(base.onView).toHaveBeenCalledWith("mic");
  });

  it("the screen list marks the one in use, and a pick switches to it", () => {
    render({ view: "screen" });
    expect(options().map((o) => o.textContent)).toEqual(["Built-in", "DELL U2720Q"]);
    expect(options().map((o) => o.getAttribute("aria-selected"))).toEqual(["true", "false"]);
    act(() => options()[1].click());
    expect(base.onScreen).toHaveBeenCalledWith("d2");
  });

  it("the microphone list picks microphones only, and Back returns to the rows", () => {
    render({ view: "mic" });
    act(() => options()[1].click());
    expect(base.mic!.onPick).toHaveBeenCalledWith("m2");
    expect(base.camera!.onPick).not.toHaveBeenCalled();
    act(() => host.querySelector<HTMLButtonElement>('[aria-label="Back"]')!.click());
    expect(base.onView).toHaveBeenCalledWith("rows");
  });

  it("a source that has nothing to choose from cannot be opened", () => {
    render({ camera: undefined, camNote: "No camera found" });
    expect(rows()[1].querySelector("button")).toBeNull();
    expect(rows()[1].querySelector("small")!.textContent).toBe("No camera found");
  });
});
