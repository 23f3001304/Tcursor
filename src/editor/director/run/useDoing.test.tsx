// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { useDoing } from "./useDoing";

let say: (now: { folder: string; line: string }) => void;
vi.mock("../../../shared/ipc/director", () => ({
  directorStop: async () => {},
  onDirectorNow: async (heard: typeof say) => ((say = heard), () => {}),
}));

it("keeps one line for a thing that goes on, so that the others stay in sight", async () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  let now!: ReturnType<typeof useDoing>;
  const Probe = () => ((now = useDoing("C:/take")), null);
  const root = createRoot(document.createElement("div"));
  await act(async () => root.render(<Probe />));
  let end = () => {};
  await act(async () => void now.during(() => new Promise<void>((ok) => (end = ok))));
  const lines = [
    "Reading",
    "Painting, 10 %",
    "Painting, 55 %",
    "Painting, 90 %",
    "Finishing the picture, 95 %",
  ];
  await act(async () => lines.forEach((line) => say({ folder: "C:/take", line })));
  await act(async () => say({ folder: "C:/other", line: "Not ours" }));
  expect(now.doing).toEqual(["Reading", "Painting, 90 %", "Finishing the picture, 95 %"]);
  await act(async () => end());
  expect(now.doing).toEqual([]);
  act(() => root.unmount());
});
