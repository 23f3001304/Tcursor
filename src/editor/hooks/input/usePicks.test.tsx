// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc } from "../../../shared/edit";
import { DOC } from "../../shell/shellFixture";
import { usePicks, type Picks } from "./usePicks";

const doc = {
  ...DOC,
  zooms: [{ id: "z1", start_ms: 0, end_ms: 1000 }],
  captions: [{ id: "c1", start_ms: 0, end_ms: 1000, text: "hi", words: [] }],
} as unknown as EditDoc;

let root: Root, at: HTMLDivElement, now: Picks;
function Probe() {
  now = usePicks(doc);
  return null;
}

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  localStorage.clear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  act(() => root.render(<Probe />));
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("opens the picked thing's panel and leaves the tools on the page you chose", () => {
  act(() => now.openSection("effects"));
  for (const id of ["z1", "c1"]) {
    act(() => now.pick([id]));
    expect(now.onItem).toBe(true);
    expect(now.section).toBe("effects");
  }
  act(() => now.pick([]));
  expect(now.onItem).toBe(false);
});

it("keeps the panel open when you open another page of tools", () => {
  act(() => now.pick(["z1"]));
  act(() => now.openSection("sound"));
  expect(now.onItem).toBe(true);
  expect(now.section).toBe("sound");
});

it("stays shut for a caption picked in the list, until asked for", () => {
  act(() => now.pick(["c1"], "list"));
  expect(now.onItem).toBe(false);
  act(() => now.openItem());
  expect(now.onItem).toBe(true);
});
