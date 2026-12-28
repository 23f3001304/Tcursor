// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { MakeNow, MakeStatus } from "../../../../shared/ipc/make";
import { EMPTY, READY } from "../../../hooks/make/makeFixture";
import { MakingSettings } from "./MakingSettings";

const invoke = vi.hoisted(() => vi.fn());
let tell: (now: MakeNow) => void;
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (_: string, heard: (e: { payload: MakeNow }) => void) => {
    tell = (payload) => heard({ payload });
    return () => {};
  },
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => "E:/Big disk" }));

let root: Root, at: HTMLDivElement, status: MakeStatus;
let fetched: (s: MakeStatus) => void;
const button = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>("button")].find((b) => (b.ariaLabel ?? b.textContent) === name)!;
const click = (name: string) => act(async () => button(name).click());
const open = async (s: MakeStatus) => {
  status = s;
  await act(async () => root.render(<MakingSettings />));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  invoke.mockReset();
  invoke.mockImplementation((name: string, a?: { change?: Partial<MakeStatus>; key?: string }) => {
    if (name === "make_choose") status = { ...status, ...a!.change };
    if (name === "make_set_key") status = { ...status, keys: a!.key ? ["google"] : [] };
    if (name === "make_remove") status = EMPTY;
    if (name === "make_fetch") return new Promise((ok) => (fetched = ok));
    return Promise.resolve(status);
  });
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("fetches nothing before the button that names the size was pressed", async () => {
  await open(EMPTY);
  expect(invoke.mock.calls.map((c) => c[0])).toEqual(["make_status"]);
  status = { ...EMPTY, packs: EMPTY.packs.map((p, i) => ({ ...p, busy: i === 0 })) };
  await click("Fetch 5.4 GB");
  expect(invoke).toHaveBeenCalledWith("make_fetch", { key: "pictures" });
  await act(async () => tell({ line: "2.7 GB of 5.4 GB", part: 0.5 }));
  expect(at.querySelector("[role=progressbar]")!.ariaLabel).toBe("2.7 GB of 5.4 GB");
  await click("Stop");
  expect(invoke).toHaveBeenLastCalledWith("make_fetch_stop");
  const half = { ...EMPTY.packs[0], left: "2.7 GB", begun: true };
  await act(async () => fetched({ ...EMPTY, packs: [half, ...EMPTY.packs.slice(1)] }));
  expect(button("Fetch the other 2.7 GB")).toBeDefined();
  expect(button("Change")).toBeUndefined();
});

it("shows what is there and takes it away again", async () => {
  await open(READY);
  expect(at.textContent).toContain("Ready on this computer, 5.4 GB");
  await click("Remove");
  expect(invoke).toHaveBeenLastCalledWith("make_remove", { key: "pictures" });
  expect(button("Fetch 5.4 GB")).toBeDefined();
});

it("keeps what is fetched in a folder of their choice", async () => {
  await open(EMPTY);
  await click("Change");
  expect(invoke).toHaveBeenLastCalledWith("make_choose", { change: { folder: "E:/Big disk" } });
});

it("asks for a key at a service and never shows it again", async () => {
  await open(READY);
  await click("Google");
  expect(at.textContent).toContain("gets your words");
  const field = at.querySelector<HTMLInputElement>("input[type=password]")!;
  expect(field.ariaLabel).toBe("Key from your Google account");
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, "test-key");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await click("Save");
  expect(invoke).toHaveBeenCalledWith("make_set_key", { of: "google", key: "test-key" });
  expect(at.innerHTML).not.toContain("test-key");
  expect(at.textContent).toContain("Your key is saved in Windows");
});

it("offers 3D models as an experiment that is off", async () => {
  await open(READY);
  expect(at.textContent).toContain("An experiment");
  expect(button("Fetch 4.2 GB")).toBeUndefined();
  await act(async () =>
    at.querySelectorAll<HTMLButtonElement>('[aria-label="Where 3D models are made"] button')[1].click(),
  );
  expect(invoke).toHaveBeenLastCalledWith("make_choose", { change: { models: "here" } });
  expect(button("Fetch 4.2 GB")).toBeDefined();
});

it("offers better voices, and the larger ones only beside the small ones", async () => {
  const voice = (at_: number) =>
    act(async () =>
      at.querySelectorAll<HTMLButtonElement>('[aria-label="Whose voices speak"] button')[at_].click(),
    );
  await open(READY);
  expect(at.textContent).toContain("sound read out");
  await voice(1);
  expect(invoke).toHaveBeenCalledWith("make_choose", { change: { voices: "here" } });
  expect(invoke).toHaveBeenLastCalledWith("voice_list");
  expect(button("Fetch 146 MB")).toBeDefined();
  expect(button("Fetch 2.8 GB")).toBeUndefined();
  await open({ ...status, packs: status.packs.map((p) => (p.key === "voices" ? { ...p, left: "" } : p)) });
  await voice(1);
  expect(button("Fetch 2.8 GB")).toBeDefined();
  await voice(2);
  expect(at.querySelector<HTMLInputElement>("input[type=password]")!.ariaLabel).toBe(
    "Key from your ElevenLabs account",
  );
});
