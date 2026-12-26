// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const emitters: Record<string, (payload?: unknown) => void> = {};
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, cb: (e: { payload: unknown }) => void) => {
    emitters[name] = (payload) => cb({ payload });
    return Promise.resolve(() => {});
  },
}));
const cancelExport = vi.fn(() => Promise.resolve());
vi.mock("../../../shared/ipc", () => ({ cancelExport: () => cancelExport() }));

import { useExportState } from "./useExportState";

let s: ReturnType<typeof useExportState>;
let root: Root;
const warn = vi.fn();
const Harness = () => {
  s = useExportState(warn);
  return null;
};
const emit = (name: string, payload?: unknown) => act(() => emitters[name](payload));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.clearAllMocks();
  root = createRoot(document.createElement("div"));
  act(() => root.render(<Harness />));
});
afterEach(() => act(() => root.unmount()));

it("stops when it is told to, and is then as if nothing had been exported", async () => {
  act(() => s.startExport());
  emit("export-progress", 40);
  await act(async () => s.cancel());
  expect(cancelExport).toHaveBeenCalledTimes(1);
  expect([s.exporting, s.pct]).toEqual([true, 40]);
  emit("export-cancelled");
  expect([s.exporting, s.pct, s.exportDone, s.exportError]).toEqual([false, 0, false, null]);
});

it("clears the way after the export that was in the way is cancelled", () => {
  act(() => s.setExportError("Another video is being exported. Wait for it, or cancel it first."));
  emit("export-cancelled");
  expect(s.exportError).toBeNull();
});

it("says so when it cannot be cancelled", async () => {
  cancelExport.mockImplementationOnce(() => Promise.reject("no such command"));
  await act(async () => s.cancel());
  expect(warn).toHaveBeenCalledWith("no such command");
});
