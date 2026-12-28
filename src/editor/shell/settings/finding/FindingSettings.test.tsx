// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Objects } from "../../../hooks/doc/useObjects";
import { FindingSettings } from "./FindingSettings";

let root: Root, at: HTMLDivElement;
const remove = vi.fn();
const show = (over: Partial<Objects>) =>
  act(() => root.render(<FindingSettings objects={{ fetchWhy: "", remove, ...over } as Objects} />));
const button = (name: string) => [...at.querySelectorAll("button")].find((b) => b.textContent === name);

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  remove.mockReset();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("offers to remove what is there, and says why that did not work", () => {
  show({ models: { there: true, size: "176 MB", left: null }, fetchWhy: "They are in use." });
  expect(at.textContent).toContain("Ready on this computer, 176 MB");
  expect(at.querySelector("[role=alert]")?.textContent).toBe("They are in use.");
  act(() => button("Remove")!.click());
  expect(remove).toHaveBeenCalledOnce();
});

it("offers to fetch what is not there, and to remove what is half there", () => {
  show({ models: { there: false, size: "176 MB", left: null } });
  expect(button("Fetch 176 MB")).toBeDefined();
  expect(button("Remove")).toBeUndefined();
  show({ models: { there: false, size: "176 MB", left: "90 MB" } });
  expect(button("Fetch 90 MB")).toBeDefined();
  expect(button("Remove")).toBeDefined();
});
