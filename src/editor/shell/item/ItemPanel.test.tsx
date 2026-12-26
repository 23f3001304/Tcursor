// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc } from "../../../shared/edit";
import { pickedOf } from "../../model/selected";
import { NO_PICKS, DOC, shellProps } from "../shellFixture";
import { ItemPanel } from "./ItemPanel";

const doc = {
  ...DOC,
  cuts: [{ id: "k1", start_ms: 1000, end_ms: 4000 }],
} as unknown as EditDoc;

let root: Root, at: HTMLDivElement;
const pick = vi.fn();
const show = (ids: string[]) => {
  const picked = pickedOf(doc, ids);
  const picks = { ...NO_PICKS, picks: ids, picked, onItem: picked !== null, pick };
  act(() => root.render(<ItemPanel atOnce p={shellProps({ doc, picks })} />));
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("is not there until something is picked, then says what and when", () => {
  show([]);
  expect(at.querySelector("aside")).toBeNull();
  show(["k1"]);
  expect(at.querySelector("h2")!.textContent).toBe("Cut");
  expect(at.querySelector(".e-page-time")!.textContent).toBe("0:01 to 0:04");
});

it("lets go of the thing when closed", () => {
  show(["k1"]);
  act(() => at.querySelector<HTMLElement>('[aria-label="Close Cut"]')!.click());
  expect(pick).toHaveBeenCalledWith([]);
});
