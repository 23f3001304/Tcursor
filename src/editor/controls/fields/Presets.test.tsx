// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Presets } from "./Presets";

const options = [
  { value: "calm", label: "Calm" },
  { value: "quick", label: "Quick" },
] as const;

let host: HTMLDivElement;
let root: Root;
const onPick = vi.fn();
beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  onPick.mockReset();
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});
const show = (value: "calm" | "quick" | null) =>
  act(() => root.render(<Presets value={value} options={[...options]} onPick={onPick} ariaLabel="Feel" />));
const buttons = () => [...host.querySelectorAll<HTMLButtonElement>('[role="radio"]')];
const chosen = () => buttons().filter((b) => b.getAttribute("aria-checked") === "true");

it("a value that is one of the presets shows only the presets", () => {
  show("quick");
  expect(buttons().map((b) => b.textContent)).toEqual(["Calm", "Quick"]);
  expect(chosen().map((b) => b.textContent)).toEqual(["Quick"]);
});

it("values of the user's own say so, stay when clicked, and give way to a preset", () => {
  show(null);
  expect(chosen().map((b) => b.textContent)).toEqual(["Custom"]);
  act(() => chosen()[0].click());
  expect(onPick).not.toHaveBeenCalled();
  act(() => buttons()[0].click());
  expect(onPick).toHaveBeenCalledWith("calm");
});
