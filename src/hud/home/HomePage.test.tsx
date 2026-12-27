// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { FIRST } from "../devices/choices";
import { HomePage } from "./HomePage";

const cancelExport = vi.hoisted(() => vi.fn(() => Promise.resolve()));
vi.mock("../../shared/ipc", () => ({ cancelExport }));
vi.mock("../preview/pictures/useLive", () => ({ useLive: () => ({ ref: { current: null }, aspect: null }) }));

const base: Parameters<typeof HomePage>[0] = {
  targets: [
    { id: "display:0", label: "Display 1: \\\\.\\DISPLAY1 (2560x1440, Primary)", kind: "display" },
    { id: "window:7", label: "App: Notepad", kind: "window" },
  ],
  screenId: "display:0",
  mics: [
    { id: "m1", label: "Microphone (Yeti X)" },
    { id: "m2", label: "Headset (WH-1000XM4)" },
  ],
  micId: "m1",
  cameras: [{ id: "c1", label: "Insta360 Link 2C" }],
  camId: "c1",
  cam: { ref: () => {}, on: true, failed: false },
  choices: FIRST,
  choose: vi.fn(),
  look: undefined,
  paper: "",
  exporting: null,
  onScreens: vi.fn(),
  onRecord: vi.fn(),
};

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement("div");
  host.className = "hud";
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.clearAllMocks();
});
const render = (p: Partial<typeof base> = {}) => act(() => root.render(<HomePage {...base} {...p} />));
const rows = () => [...host.querySelectorAll<HTMLElement>(".h-row")];
const words = () =>
  rows().map((r) => [r.querySelector("b")!.textContent, r.querySelector("small")!.textContent]);
const switches = () => rows().map((r) => r.querySelector<HTMLButtonElement>('[role="switch"]'));

describe("HomePage", () => {
  it("lists the four sources with what each one is set to", () => {
    render();
    expect(words()).toEqual([
      ["Screen", "2560 by 1440"],
      ["Camera", "Insta360 Link 2C"],
      ["Microphone", "Yeti X"],
      ["Computer sound", "What you hear while recording"],
    ]);
  });

  it("a switch only turns its source on or off", () => {
    render();
    act(() => switches()[2]!.click());
    expect(base.choose).toHaveBeenCalledWith({ micOn: false });
    expect(host.querySelector('[role="listbox"]')).toBeNull();
  });

  it("pressing a device's words opens its list, and a pick changes the device", () => {
    render();
    act(() => rows()[2].querySelector<HTMLButtonElement>(".h-main")!.click());
    const options = [...host.querySelectorAll<HTMLButtonElement>('[role="option"]')];
    expect(options.map((o) => o.textContent)).toEqual(["Yeti X", "WH-1000XM4"]);
    act(() => options[1].click());
    expect(base.choose).toHaveBeenCalledWith({ mic: "m2" });
    expect(host.querySelector('[role="listbox"]')).toBeNull();
  });

  it("without a camera there is no bubble, no switch and no list", () => {
    render({ cameras: [], camId: null, cam: { ...base.cam, on: false } });
    expect(words()[1]).toEqual(["Camera", "No camera found"]);
    expect(switches()[1]).toBeNull();
    expect(rows()[1].querySelector("button")).toBeNull();
    expect(host.querySelector(".h-cam")).toBeNull();
  });

  it("says so when a camera is there but does not answer", () => {
    render({ cam: { ...base.cam, on: false, failed: true } });
    expect(words()[1][1]).toBe("No picture. Is it in use elsewhere?");
  });

  it("a window shows as a window with its own title", () => {
    render({ screenId: "window:7" });
    expect(words()[0]).toEqual(["Window", "Notepad"]);
    act(() => rows()[0].querySelector<HTMLButtonElement>("button")!.click());
    expect(base.onScreens).toHaveBeenCalledTimes(1);
  });

  it("Record records, and shows the export instead while one runs", () => {
    render();
    const record = () => host.querySelector<HTMLButtonElement>(".h-record")!;
    act(() => record().click());
    expect(base.onRecord).toHaveBeenCalledTimes(1);
    render({ exporting: 42 });
    act(() => record().click());
    expect(base.onRecord).toHaveBeenCalledTimes(1);
    expect(host.querySelector("[role=status]")!.textContent).toBe("Exporting 42%");
    act(() => host.querySelector<HTMLButtonElement>(".h-stop")!.click());
    expect(cancelExport).toHaveBeenCalledTimes(1);
  });
});
