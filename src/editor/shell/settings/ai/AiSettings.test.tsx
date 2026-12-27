// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { AiStatus } from "../../../../shared/ipc/director";
import { STATUS } from "../../../director/way/aiFixture";
import { AiSettings } from "./AiSettings";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

let root: Root, at: HTMLDivElement, status: AiStatus;
const button = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>("button")].find(
    (b) => b.textContent === name || b.ariaLabel === name,
  )!;
const click = (name: string) => act(async () => button(name).click());
const open = async (over: Partial<AiStatus> = {}) => {
  status = { ...STATUS, ...over };
  await act(async () => root.render(<AiSettings />));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  invoke.mockReset();
  invoke.mockImplementation(async (name: string, a: { change: Partial<AiStatus>; key: string }) => {
    if (name === "director_choose") status = { ...status, ...a.change };
    if (name === "director_set_key") status = { ...status, key: a.key !== "" };
    return status;
  });
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("takes a key once and never shows it again", async () => {
  await open({ key: false });
  const field = at.querySelector<HTMLInputElement>("input[type=password]")!;
  await act(async () => {
    const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    set.call(field, " test-key ");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await click("Save");
  expect(invoke).toHaveBeenCalledWith("director_set_key", { key: "test-key" });
  expect(at.innerHTML).not.toContain("test-key");
  expect(at.textContent).toContain("Your key is saved in Windows");
  await click("Remove");
  expect(invoke).toHaveBeenLastCalledWith("director_set_key", { key: "" });
  expect(at.querySelector("input[type=password]")).not.toBeNull();
});

it("lets the user take their yes back", async () => {
  await open();
  await click("Let Claude see my recordings");
  expect(invoke).toHaveBeenLastCalledWith("director_choose", { change: { agreed: false } });
});

it("shows the line that adds TCursor to their own Claude", async () => {
  await open();
  await click("Your own Claude");
  expect(at.querySelector("textarea")!.value).toBe(STATUS.mcp_line);
  expect(at.textContent).not.toContain("Claude Code");
});

it("says why something was not saved", async () => {
  await open();
  invoke.mockRejectedValueOnce("Windows did not remove the key.");
  await click("Remove");
  expect(at.querySelector(".e-err")!.textContent).toBe("Windows did not remove the key.");
});
