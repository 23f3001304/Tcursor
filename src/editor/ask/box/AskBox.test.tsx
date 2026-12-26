// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { NO_PLAN, shellProps } from "../../shell/shellFixture";
import { AskBox } from "./AskBox";

let root: Root, at: HTMLDivElement;
const ask = vi.fn();
const show = (plan: Partial<typeof NO_PLAN> = {}) =>
  act(async () => root.render(<AskBox p={shellProps({ ask, plan: { ...NO_PLAN, ...plan } })} />));
const field = () => at.querySelector<HTMLInputElement>("#e-ask")!;
const row = (name: string) =>
  [...at.querySelectorAll<HTMLButtonElement>(".e-menu-row")].find((b) => b.textContent!.includes(name))!;
const press = async (name: string) => {
  await act(async () => field().focus());
  await act(async () => row(name).click());
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  ask.mockClear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("is empty again after an idea that was done at once", async () => {
  await show();
  await press("Zoom in where I click");
  expect(ask).toHaveBeenCalledWith("Zoom in where I click");
  expect(field().value).toBe("");
});

it("shows the question while the AI looks, and is empty after the answer", async () => {
  await show();
  ask.mockImplementation(() => root.render(<AskBox p={shellProps({ ask, plan: LOOKING })} />));
  await press("Tidy up this recording");
  expect(field().value).toBe("Tidy up this recording");
  await show();
  expect(field().value).toBe("");
});

const LOOKING = { ...NO_PLAN, phase: "asking" as const };
