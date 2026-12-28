// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Asset } from "../../../../../shared/ipc/graphics";
import type { MakeAsk, MakeNow, MakeStatus } from "../../../../../shared/ipc/make";
import { assetsNow } from "../../../../hooks/assets/assets";
import { EMPTY, READY } from "../../../../hooks/make/makeFixture";
import { makeLike } from "../../../../hooks/make/making";
import { MakeBox } from "./MakeBox";

const ASSET: Asset = {
  ...{ id: "a-fox-1", name: "A fox", kind: "picture", size: [100, 100], frames: 1, fps: 0 },
  ...{ parts: [], moves: [], from: "", added_ms: 0, thumb: null },
  made: { ask: { what: "picture", say: "a fox", kind: "character", like: [], seed: 7 }, by: "FLUX" },
};
let status: MakeStatus;
let tell: (now: MakeNow) => void;
let end: { ok: (a: Asset) => void; no: (e: string) => void };
const asked: MakeAsk[] = [];
const stop = vi.fn();
vi.mock("../../../../../shared/ipc/make", async (all) => ({
  ...(await all<object>()),
  makeStatus: async () => status,
  makeStart: (ask: MakeAsk) => (asked.push(ask), new Promise((ok, no) => (end = { ok, no }))),
  makeStop: async () => stop(),
  onMakeNow: async (heard: typeof tell) => ((tell = heard), () => {}),
}));

let root: Root, at: HTMLDivElement;
const openSettings = vi.fn();
const button = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>("button")].find((b) => (b.ariaLabel ?? b.textContent) === name)!;
const click = (name: string) => act(async () => button(name).click());
const write = (text: string) =>
  act(async () => {
    const el = at.querySelector<HTMLInputElement>('[aria-label="Make a picture"]')!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
const show = (s: MakeStatus) => {
  status = s;
  return act(async () => root.render(<MakeBox openSettings={openSettings} />));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  asked.length = 0;
  makeLike(null);
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("leads to the settings as long as nothing is set up", async () => {
  await show(EMPTY);
  expect(at.querySelector("input")).toBeNull();
  await click("Set it up");
  expect(openSettings).toHaveBeenCalled();
});

it("makes a picture of the kind that was picked, shows how far it is and puts it first", async () => {
  await show(READY);
  expect(button("3D model")).toBeUndefined();
  await click("Character");
  await write("  a small fox ");
  await click("Ask for it");
  expect(asked).toEqual([{ what: "picture", kind: "character", say: "a small fox", like: [] }]);
  await act(async () => tell({ line: "Painting", part: 0.42 }));
  const bar = at.querySelector("[role=progressbar]")!;
  expect([bar.ariaLabel, bar.getAttribute("aria-valuenow")]).toEqual(["Painting", "42"]);
  await click("Stop");
  expect(stop).toHaveBeenCalled();
  await act(async () => end.ok(ASSET));
  expect(at.querySelector("[role=progressbar]")).toBeNull();
  expect(assetsNow()[0]).toBe(ASSET);
});

it("says why it was not made, and says nothing when it was stopped", async () => {
  await show(READY);
  await write("a fox");
  await click("Ask for it");
  await act(async () => end.no("There is not enough memory."));
  expect(at.querySelector("[role=alert]")!.textContent).toBe("There is not enough memory.");
  await click("Ask for it");
  expect(at.querySelector("[role=alert]")).toBeNull();
  await act(async () => end.no("Stopped."));
  expect(at.querySelector("[role=alert]")).toBeNull();
});

it("makes one like another, and a model when that is on", async () => {
  await show({ ...READY, no_model: null });
  await act(async () => makeLike(ASSET));
  expect(at.querySelector('[aria-checked="true"]')!.textContent).toBe("Character");
  expect(at.textContent).toContain("Like A fox");
  await click("3D model");
  await write("a fox");
  await click("Ask for it");
  expect(asked).toEqual([{ what: "model", kind: "object", say: "a fox", like: ["a-fox-1"] }]);
  await act(async () => end.no("Stopped."));
  await click("Not like A fox");
  expect(at.textContent).not.toContain("Like A fox");
});
