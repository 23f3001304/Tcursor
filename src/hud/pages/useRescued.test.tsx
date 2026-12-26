// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { StrictMode, act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { recoverTakes } from "../../shared/ipc";
import { useRescued } from "./useRescued";

vi.mock("../../shared/ipc", () => ({ recoverTakes: vi.fn() }));

let root: Root;
const [open, showAll] = [vi.fn(), vi.fn()];
let seen: ReturnType<typeof useRescued>;
function Probe() {
  seen = useRescued(open, showAll);
  return null;
}
const start = () =>
  act(async () =>
    root.render(
      <StrictMode>
        <Probe />
      </StrictMode>,
    ),
  );

beforeEach(() => {
  root = createRoot(document.createElement("div"));
});
afterEach(() => {
  act(() => root.unmount());
  vi.resetAllMocks();
});

it("says nothing after an ordinary start, or when the question fails", async () => {
  vi.mocked(recoverTakes).mockResolvedValueOnce([]).mockRejectedValue(new Error("no"));
  await start();
  expect(seen.note).toBeNull();
});

it("opens the one recording that was cut off, though only the first answer has it", async () => {
  vi.mocked(recoverTakes).mockResolvedValueOnce(["C:/takes/rec-1"]).mockResolvedValue([]);
  await start();
  expect(seen.note?.text).toContain("Your last recording");
  act(() => seen.note?.onOpen?.());
  expect(open).toHaveBeenCalledWith("C:/takes/rec-1");
  expect(seen.note).toBeNull();
});

it("shows the list when there are several", async () => {
  vi.mocked(recoverTakes).mockResolvedValueOnce(["a", "b"]).mockResolvedValue([]);
  await start();
  expect(seen.note?.text).toContain("2 recordings");
  act(() => seen.note?.onOpen?.());
  expect(showAll).toHaveBeenCalledTimes(1);
  expect(open).not.toHaveBeenCalled();
});
