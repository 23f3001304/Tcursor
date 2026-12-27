// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { useRecordingFlow } from "./useRecordingFlow";

const start = vi.hoisted(() => ({ done: (_: string) => {}, failed: (_: string) => {}, calls: 0 }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock("../../shared/ipc", () => ({
  startRecording: () => {
    start.calls++;
    return new Promise<string>((ok, no) => Object.assign(start, { done: ok, failed: no }));
  },
}));

let flow: ReturnType<typeof useRecordingFlow>;
const webcam = { start: vi.fn(), stop: vi.fn(() => Promise.resolve()), hold: vi.fn() };
const lastFolderRef = { current: "" };

function Flow() {
  flow = useRecordingFlow({
    micOn: false,
    micId: null,
    displayId: null,
    sysOn: false,
    gameMode: false,
    camOn: false,
    camStream: () => null,
    webcam,
    lastFolderRef,
  });
  return null;
}

let root: Root;
beforeEach(() => {
  start.calls = 0;
  root = createRoot(document.createElement("div"));
  act(() => root.render(<Flow />));
});
afterEach(() => act(() => root.unmount()));

describe("the start of a take", () => {
  it("shows at the click, long before the recorder answers, and a second click changes nothing", async () => {
    expect(flow.phase).toBe("idle");
    act(() => void flow.toggle());
    expect(flow.phase).toBe("starting");
    act(() => void flow.toggle());
    expect(start.calls).toBe(1);
    await act(async () => start.done("C:/rec-1"));
    expect(flow.phase).toBe("recording");
  });

  it("that fails goes back and says why", async () => {
    act(() => void flow.toggle());
    await act(async () => start.failed("no encoder"));
    expect(flow.phase).toBe("idle");
    expect(flow.err).toBe("Recording failed: no encoder");
    act(() => void flow.toggle());
    expect(flow.phase).toBe("starting");
    expect(flow.err).toBeNull();
  });
});
