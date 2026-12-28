// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";

const demo = vi.hoisted(() => ({
  demoReady: vi.fn(() => Promise.resolve({ eyes: true, open: false })),
  demoPlan: vi.fn(),
  demoFilm: vi.fn(),
  demoStop: vi.fn(() => Promise.resolve()),
  demoOpen: vi.fn(() => Promise.resolve()),
  demoClose: vi.fn(() => Promise.resolve()),
  heard: null as null | ((n: { line: string; part: number }) => void),
}));
vi.mock("../../shared/ipc/demo", () => ({
  ...demo,
  onDemoNow: (f: typeof demo.heard) => {
    demo.heard = f;
    return Promise.resolve(() => {});
  },
}));

const base = {
  targets: [
    { id: "display:0", label: "Display 1", kind: "display" },
    { id: "window:0x7", label: "App: Notepad", kind: "window" },
  ],
  findTargets: vi.fn(),
  onDone: vi.fn(() => Promise.resolve()),
};

let host: HTMLDivElement;
let root: Root;
beforeEach(async () => {
  vi.resetModules();
  host = document.createElement("div");
  host.className = "hud";
  document.body.appendChild(host);
  root = createRoot(host);
  const { DemoPage } = await import("./DemoPage");
  await act(async () => root.render(<DemoPage {...base} />));
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.clearAllMocks();
});

const named = <T extends HTMLElement>(name: string) =>
  [...document.querySelectorAll<T>("button, input, textarea")].find(
    (b) => b.ariaLabel === name || b.getAttribute("aria-label") === name || b.textContent === name,
  )!;
const click = (name: string) => act(async () => named(name).click());
const write = (name: string, value: string) =>
  act(async () => {
    const el = named<HTMLInputElement>(name);
    const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement : HTMLInputElement;
    Object.getOwnPropertyDescriptor(proto.prototype, "value")!.set!.call(el, value);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
const steps = () => [...host.querySelectorAll(".h-step")];

describe("DemoPage", () => {
  it("plans the steps from an address and a sentence, and records them", async () => {
    demo.demoPlan.mockResolvedValue([{ do: "click", on: "Start a plan" }]);
    demo.demoFilm.mockResolvedValue("C:/takes/rec-1");
    expect(named<HTMLButtonElement>("Plan the steps").disabled).toBe(true);
    await write("Address", " rowan.test ");
    await write("What it shows", "How a plan begins");
    await click("Plan the steps");
    expect(demo.demoPlan).toHaveBeenCalledWith("rowan.test", "How a plan begins", false);
    expect(steps()).toHaveLength(1);
    await click("Record");
    expect(demo.demoFilm).toHaveBeenCalledWith({
      at: "rowan.test",
      show: "How a plan begins",
      tall: false,
      steps: [{ do: "click", on: "Start a plan" }],
      sends: false,
    });
    expect(base.onDone).toHaveBeenCalledWith("C:/takes/rec-1");
  });

  it("steps can be added, changed, moved and taken away, and Record waits until they are whole", async () => {
    await write("Address", "rowan.test");
    await click("Add a step");
    expect(named<HTMLButtonElement>("Record").disabled).toBe(true);
    await write("Name on the page", "Prices");
    expect(named<HTMLButtonElement>("Record").disabled).toBe(false);
    await click("Add a step");
    const names = () => [...host.querySelectorAll<HTMLInputElement>(".h-step input")].map((i) => i.value);
    expect(names()).toEqual(["Prices", ""]);
    await act(async () => steps()[1].querySelector<HTMLElement>('[aria-label="Move up"]')!.click());
    expect(names()).toEqual(["", "Prices"]);
    await act(async () => steps()[0].querySelector<HTMLElement>('[aria-label="Remove"]')!.click());
    expect(names()).toEqual(["Prices"]);
  });

  it("says at the step what went wrong, and lets the person do what TCursor does not", async () => {
    await write("Address", "rowan.test");
    await click("Add a step");
    await write("Name on the page", "Sign in");
    demo.demoFilm.mockRejectedValue({ step: 1, why: "This signs in.", person: true });
    demo.demoReady.mockResolvedValue({ eyes: true, open: false });
    await click("Record");
    expect(steps()[0].querySelector('[role="alert"]')!.textContent).toBe("This signs in.");
    demo.demoReady.mockResolvedValue({ eyes: true, open: true });
    await click("Open the page and do it yourself");
    expect(demo.demoOpen).toHaveBeenCalledWith("rowan.test");
    expect(host.textContent).toContain("Leave it open and press Record");
  });

  it("shows what it is doing, and Stop ends it without a complaint", async () => {
    let fail = (_: unknown) => {};
    demo.demoFilm.mockReturnValue(new Promise((_, no) => (fail = no)));
    await write("Address", "rowan.test");
    await click("Add a step");
    await write("Name on the page", "Prices");
    await click("Record");
    await act(async () => demo.heard!({ line: 'Click "Prices"', part: 0.4 }));
    expect(host.querySelector("[role=status]")!.textContent).toBe('Click "Prices"');
    await click("Stop");
    expect(demo.demoStop).toHaveBeenCalledTimes(1);
    await act(async () => fail({ step: 1, why: "Stopped.", person: false }));
    expect(host.querySelector('[role="alert"]')).toBeNull();
    expect(named("Record")).toBeTruthy();
  });

  it("what it types is only sent after a yes, which counts for that film", async () => {
    await write("Address", "lumo.test");
    await click("Add a step");
    await write("Name on the page", "Ask Lumo");
    demo.demoFilm.mockRejectedValueOnce({ step: 1, why: "This sends.", person: false, ask: true });
    await click("Record");
    demo.demoFilm.mockResolvedValue("C:/takes/rec-2");
    await click("Allow it for this film");
    expect(demo.demoFilm.mock.lastCall![0]).toMatchObject({ sends: true });
    await click("Record");
    expect(demo.demoFilm.mock.lastCall![0]).toMatchObject({ sends: false });
  });

  it("an open window is picked from a list, and the mouse is spoken of", async () => {
    await click("Open window");
    expect(host.textContent).toContain("Move it, or press Esc");
    expect(named("Address")).toBeUndefined();
    expect(host.textContent).toContain("Choose a window");
  });
});
