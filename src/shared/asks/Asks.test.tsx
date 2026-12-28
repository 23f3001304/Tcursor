// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { Ask } from "../ipc/demo";
import { Asks } from "./Asks";

const ipc = vi.hoisted(() => ({
  asksWaiting: vi.fn(),
  asksAnswer: vi.fn(() => Promise.resolve()),
}));
vi.mock("../ipc/demo", () => ipc);

const SITE: Ask = { id: "1", kind: "site", host: "rowan.test", text: 'Click "Start"' };
const SCRIPT: Ask = { id: "2", kind: "scripts", program: "blender", project: "p", text: "import bpy" };

let root: Root;
beforeEach(() => {
  vi.useFakeTimers();
  root = createRoot(document.body.appendChild(document.createElement("div")));
});
afterEach(() => {
  act(() => root.unmount());
  document.body.replaceChildren();
  vi.useRealTimers();
  vi.clearAllMocks();
});
const show = (all: Ask[]) => {
  ipc.asksWaiting.mockResolvedValue(all);
  return act(async () => {
    root.render(<Asks />);
    await vi.advanceTimersByTimeAsync(2100);
  });
};
const button = (name: string) =>
  [...document.querySelectorAll("button")].find((b) => b.textContent === name)!;

describe("Asks", () => {
  it("is silent while nobody asks", async () => {
    await show([]);
    expect(document.querySelector("[role=alertdialog]")).toBeNull();
  });

  it("shows the whole script and passes the answer on", async () => {
    await show([SCRIPT]);
    expect(document.querySelector("h2")!.textContent).toBe("May the AI use Blender?");
    expect(document.querySelector("pre")!.textContent).toBe("import bpy");
    act(() => button("Allow").click());
    expect(ipc.asksAnswer).toHaveBeenCalledWith("2", true);
  });

  it("shows the very words that would be sent, and where to", async () => {
    await show([{ id: "3", kind: "words", host: "lumo.test", words: "Help me run", text: "Press Enter" }]);
    expect(document.querySelector("h2")!.textContent).toBe("May the AI send this to lumo.test?");
    expect(document.body.textContent).toContain("“Help me run” is sent twice");
  });

  it("anything but Allow is a no, and Enter does not allow", async () => {
    await show([SITE, SCRIPT]);
    expect(document.querySelector("h2")!.textContent).toBe("May the AI record on rowan.test?");
    const press = (key: string) =>
      act(
        () =>
          void document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true })),
      );
    press("Enter");
    expect(ipc.asksAnswer).not.toHaveBeenCalled();
    press("Escape");
    expect(ipc.asksAnswer.mock.calls).toEqual([["1", false]]);
  });
});
