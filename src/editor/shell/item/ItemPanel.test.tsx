// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { madeOf, readyOf } from "../../../shared/made/recipes";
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

it("lets an effect of your own be renamed right in the title", () => {
  const made = { ...madeOf(readyOf("one-bit")!), name: "One bit" };
  const looks = [look("m", "made-picture", 0, 4000, { made })];
  const own = { ...doc, looks };
  const applyOp = vi.fn(async () => own);
  const picks = { ...NO_PICKS, picks: ["m"], picked: pickedOf(own, ["m"]), onItem: true, pick };
  act(() => root.render(<ItemPanel atOnce p={shellProps({ doc: own, picks, applyOp })} />));
  const field = at.querySelector<HTMLInputElement>('h2 [aria-label="Name of this effect"]')!;
  expect(field.value).toBe("One bit");
  act(() => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, " Old screen ");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
  act(() => void field.dispatchEvent(new FocusEvent("focusout", { bubbles: true })));
  expect(applyOp).toHaveBeenCalledWith({ op: "update_look", id: "m", made: { name: "Old screen" } });
});

it("lets go of the thing when closed", () => {
  show(["k1"]);
  act(() => at.querySelector<HTMLElement>('[aria-label="Close Cut"]')!.click());
  expect(pick).toHaveBeenCalledWith([]);
});
