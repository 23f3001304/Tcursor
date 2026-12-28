// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { MakeStatus } from "../../../../shared/ipc/make";
import type { Models } from "../../../../shared/ipc/models";
import { READY } from "../../../hooks/make/makeFixture";
import { models } from "../../../hooks/models/modelsFixture";
import { MakingSettings } from "./MakingSettings";

const invoke = vi.hoisted(() => vi.fn());
let tell: (now: Models) => void;
let known: Models;
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, heard: (e: { payload: Models }) => void) => {
    if (name === "models-now") tell = (payload) => heard({ payload });
    return () => {};
  },
}));

let root: Root, at: HTMLDivElement, status: MakeStatus;
const button = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>("button")].find((b) => (b.ariaLabel ?? b.textContent) === name)!;
const click = (name: string) => act(async () => button(name).click());
const open = async (s: MakeStatus) => {
  status = s;
  await act(async () => root.render(<MakingSettings />));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  known = models();
  invoke.mockReset();
  invoke.mockImplementation((name: string, a?: { change?: Partial<MakeStatus>; key?: string }) => {
    if (name === "make_choose") status = { ...status, ...a!.change };
    if (name === "make_set_key") status = { ...status, keys: a!.key ? ["google"] : [] };
    if (name === "models_all") return Promise.resolve(known);
    return Promise.resolve(status);
  });
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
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
  expect(button("Download 4.2 GB")).toBeUndefined();
  await act(async () =>
    at.querySelectorAll<HTMLButtonElement>('[aria-label="Where 3D models are made"] button')[1].click(),
  );
  expect(invoke).toHaveBeenCalledWith("make_choose", { change: { models: "here" } });
  expect(button("Download 4.2 GB")).toBeDefined();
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
  expect(invoke).toHaveBeenCalledWith("voice_list");
  expect(button("Download 146 MB")).toBeDefined();
  expect(button("Download 2.8 GB")).toBeUndefined();
  known = models({ voices: { state: "ready" } });
  await act(async () => tell(known));
  expect(button("Download 2.8 GB")).toBeDefined();
  await voice(2);
  expect(at.querySelector<HTMLInputElement>("input[type=password]")!.ariaLabel).toBe(
    "Key from your ElevenLabs account",
  );
});
