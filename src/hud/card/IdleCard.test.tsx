// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { IdleCard } from "./IdleCard";

const base: Parameters<typeof IdleCard>[0] = {
  page: "home",
  onPage: vi.fn(),
  note: null,
  onDismiss: vi.fn(),
  onMinimize: vi.fn(),
  onClose: vi.fn(),
  children: <p>body</p>,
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
const render = (p: Partial<typeof base>) => act(() => root.render(<IdleCard {...base} {...p} />));
const button = (label: string) => host.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
const labels = () => [...host.querySelectorAll(".h-head button")].map((b) => b.getAttribute("aria-label"));

describe("IdleCard", () => {
  it("the first screen has the name, the three pages and the window buttons", () => {
    render({});
    expect(host.querySelector("h1")?.textContent).toBe("TCursor");
    expect(labels()).toEqual(["Let TCursor record a demo", "Recordings", "Settings", "Minimise", "Close"]);
    act(() => button("Let TCursor record a demo")!.click());
    act(() => button("Recordings")!.click());
    act(() => button("Settings")!.click());
    expect(vi.mocked(base.onPage).mock.calls).toEqual([["demo"], ["recordings"], ["settings"]]);
  });

  it("every other page says where you are and has one way back", () => {
    render({ page: "screens" });
    expect(host.querySelector("h1")?.textContent).toBe("What to record");
    expect(labels()).toEqual(["Back", "Minimise", "Close"]);
    act(() => button("Back")!.click());
    expect(base.onPage).toHaveBeenCalledWith("home");
  });

  it("a problem is said in full, on its own, and can be put away", () => {
    const note = "Recording failed: the screen could not be captured";
    render({ note: { text: note } });
    expect(host.querySelector('[role="alert"] p')?.textContent).toBe(note);
    expect(host.querySelector('[role="alert"]')?.textContent).not.toContain("Open");
    act(() => button("Dismiss")!.click());
    expect(base.onDismiss).toHaveBeenCalledTimes(1);
  });

  it("a recording that was cut off can be opened from the note", () => {
    const onOpen = vi.fn();
    render({ note: { text: "Your last recording was cut off, but it is saved.", onOpen } });
    const open = [...host.querySelectorAll<HTMLButtonElement>('[role="alert"] button')];
    act(() => open.find((b) => b.textContent === "Open")!.click());
    expect(onOpen).toHaveBeenCalledTimes(1);
  });

  it("the window buttons work from any page", () => {
    render({ page: "settings" });
    act(() => button("Minimise")!.click());
    act(() => button("Close")!.click());
    expect(base.onMinimize).toHaveBeenCalledTimes(1);
    expect(base.onClose).toHaveBeenCalledTimes(1);
  });
});
