// @vitest-environment jsdom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { EditOp, Look } from "../../../../shared/edit";
import { look } from "../../../../shared/looks/look.fixture";
import { DOC, editsFor, NO_PICKS, shellProps } from "../../../shell/shellFixture";
import { AddBox } from "../../../timeline/add/AddBox";
import { beginAt } from "../shelves/useShelves";
import { ClickLookRow, WavesRow } from "./LookRows";

vi.mock("../../../../shared/ipc", async (real) => ({
  ...(await real<typeof import("../../../../shared/ipc")>()),
  lookStills: async () => [],
}));

vi.mock("../shelves/useShelves", () => ({ beginAt: vi.fn() }));

let root: Root, at: HTMLDivElement;
let ops: EditOp[];
const openSection = vi.fn();
const props = (looks: Look[] = [], more = {}) => {
  const doc = { ...DOC, looks };
  const edits = editsFor(doc, {
    apply: async (op) => {
      ops.push(op);
      return doc;
    },
  });
  return shellProps({ doc, edits, picks: { ...NO_PICKS, openSection }, ...more });
};
const show = (node: ReactNode) => act(async () => root.render(node));
const click = (el: Element | null | undefined) => act(async () => (el as HTMLElement).click());
const button = (name: string) =>
  [...document.querySelectorAll("button")].find((b) => b.textContent!.includes(name));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  localStorage.clear();
  ops = [];
  openSection.mockClear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("says which click effect is on, and leads to all of them", async () => {
  await show(<ClickLookRow p={props()} />);
  expect(at.textContent).toBe("Click effect: None");
  await show(<ClickLookRow p={props([look("k", "ink", 0, 9, { whole: true })])} />);
  expect(at.textContent).toBe("Click effect: Ink");
  const both = ["ink", "sparks", "jelly"].map((key) => look(key, key, 0, 9, { whole: true }));
  await show(<ClickLookRow p={props(both)} />);
  expect(at.textContent).toBe("Click effect: Ink and 2 more");
  await click(button("Ink"));
  expect(beginAt).toHaveBeenCalledWith("clicks");
  expect(openSection).toHaveBeenCalledWith("effects");
});

it("turns the living waves on and off", async () => {
  await show(<WavesRow p={props()} />);
  await click(at.querySelector('[role="switch"]'));
  await show(<WavesRow p={props([look("k", "living-waves", 0, 9, { whole: true })])} />);
  await click(at.querySelector('[role="switch"]'));
  expect(ops).toMatchObject([
    { op: "add_look", look: "living-waves", whole: true },
    { op: "remove_look", id: "k" },
  ]);
});

it("finds the new effects in the Add box once a name is typed, and leads to the whole page", async () => {
  const lineUi = { ...shellProps({}).lineUi, adding: { x: 0, y: 0, t: 2000 } };
  const onSeek = vi.fn();
  await show(<AddBox p={props([], { lineUi, onSeek })} />);
  expect(document.querySelectorAll(".e-thing")).toHaveLength(6);
  const field = document.querySelector<HTMLInputElement>('[aria-label="Find something to add"]')!;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, "page turn");
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await click(button("Page turn"));
  expect(ops[0]).toMatchObject({ op: "add_look", look: "page-turn", start_ms: 2000 });
  await show(null);
  await show(<AddBox p={props([], { lineUi, onSeek })} />);
  await click(button("All effects"));
  expect(onSeek).toHaveBeenCalledWith(2000);
  expect(openSection).toHaveBeenCalledWith("effects");
});
