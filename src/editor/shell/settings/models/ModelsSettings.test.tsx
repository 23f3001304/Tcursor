// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ModelsFar } from "../../../../shared/ipc/models";
import { models } from "../../../hooks/models/modelsFixture";
import { GROUPS, NAMES, size, tooSmall } from "./copy";
import { ModelsSettings } from "./ModelsSettings";

const { ipc, tell } = vi.hoisted(() => ({
  ipc: {
    modelsAll: vi.fn(),
    modelsFetch: vi.fn(),
    modelsStop: vi.fn(),
    modelsRemove: vi.fn(),
    modelsMove: vi.fn(),
  },
  tell: { now: (_: unknown) => {}, far: (_: ModelsFar) => {} },
}));
vi.mock("../../../../shared/ipc/models", () => ({
  ...ipc,
  onModels: async (heard: typeof tell.now) => void (tell.now = heard),
  onModelsFar: async (heard: typeof tell.far) => void (tell.far = heard),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => "E:/Big disk" }));

let root: Root, at: HTMLDivElement;
const part = (name: string) => at.querySelector<HTMLElement>(`section[aria-label="${name}"]`)!;
const button = (name: string, within: HTMLElement = at) =>
  [...within.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === name);
const click = (name: string, within?: HTMLElement) => act(async () => button(name, within)!.click());
const open = async (over: Parameters<typeof models>[0] = {}, rest: Parameters<typeof models>[1] = {}) => {
  ipc.modelsAll.mockResolvedValue(models(over, rest));
  await act(async () => root.render(<ModelsSettings />));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  Object.values(ipc).forEach((f) => f.mockReset().mockImplementation(async () => models()));
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("shows everything once, and says that none of it is needed", async () => {
  await open();
  expect(at.textContent).toContain("All of this is optional");
  expect(GROUPS.flatMap((g) => g.of).sort()).toEqual(Object.keys(NAMES).sort());
  expect(at.querySelectorAll('[data-state="missing"]')).toHaveLength(11);
  expect(ipc.modelsFetch).not.toHaveBeenCalled();
});

it("downloads what was asked for and tells how far it is", async () => {
  await open();
  const own = part("Pictures");
  ipc.modelsFetch.mockResolvedValue(
    models({ pictures: { state: "fetching" }, voices: { state: "waiting" } }),
  );
  await click("Download 5.4 GB", own);
  expect(ipc.modelsFetch).toHaveBeenCalledWith("pictures");
  act(() => tell.far({ key: "pictures", far: 0.5 }));
  expect(own.querySelector("[role=progressbar]")!.ariaLabel).toBe("2.7 GB of 5.4 GB");
  expect(part("Voices").textContent).toContain("Waits for its turn");
  expect(button("Move")!.disabled).toBe(true);
  ipc.modelsStop.mockResolvedValue(models({ pictures: { state: "part", have: 2.7e9 } }));
  await click("Stop", own);
  expect(ipc.modelsStop).toHaveBeenCalledWith("pictures");
  expect(own.textContent).toContain("2.7 GB of 5.4 GB is there");
  expect(button("Download 2.7 GB", own)).toBeDefined();
});

it("asks before it takes something away", async () => {
  await open({ finding: { state: "ready" } });
  const own = part("Finding people and things");
  expect(own.textContent).toContain("Ready, 176 MB");
  await click("Remove", own);
  expect(ipc.modelsRemove).not.toHaveBeenCalled();
  expect(own.textContent).toContain("Remove 176 MB from this computer?");
  await click("Keep it", own);
  await click("Remove", own);
  await click("Remove", own);
  expect(ipc.modelsRemove).toHaveBeenCalledWith("finding");
  expect(button("Download 176 MB", own)).toBeDefined();
});

it("says why something did not work, and offers it again", async () => {
  await open({ finding: { state: "failed", why: "There is no connection." } });
  const own = part("Finding people and things");
  expect(own.querySelector("[role=alert]")!.textContent).toBe("There is no connection.");
  ipc.modelsFetch.mockRejectedValue("There is not enough room on this disk.");
  await click("Try again", own);
  expect(own.querySelector("[role=alert]")!.textContent).toBe("There is not enough room on this disk.");
});

it("moves all of it to another folder", async () => {
  await open({}, { free: 20e9 });
  expect(at.textContent).toContain("20.0 GB are free on this disk.");
  ipc.modelsMove.mockResolvedValue(models({}, { moving: true }));
  await click("Move");
  expect(ipc.modelsMove).toHaveBeenCalledWith("E:/Big disk");
  act(() => tell.far({ key: "folder", far: 0.25 }));
  expect(part("Where it lies").querySelector("[role=progressbar]")!.ariaValueNow).toBe("25");
  expect(button("Download 5.4 GB")!.disabled).toBe(true);
});

it("does not go back to an older answer", async () => {
  await open();
  const [older, newer] = [models(), models({ finding: { state: "ready" } })];
  act(() => tell.now(newer));
  act(() => tell.now(older));
  expect(part("Finding people and things").textContent).toContain("Ready");
});

it("knows sizes, and which card is too small for what", () => {
  expect([size(175_645_706), size(5_386_000_000), size(1)]).toEqual(["176 MB", "5.4 GB", "1 MB"]);
  expect(tooSmall("eyes-large", { all: 8188 })).toBe(true);
  expect(tooSmall("eyes-large", { all: 16376 })).toBe(false);
  expect([tooSmall("captions-base", { all: 2048 }), tooSmall("eyes", null)]).toEqual([false, false]);
});
