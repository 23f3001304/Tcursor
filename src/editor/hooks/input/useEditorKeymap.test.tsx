// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { useEditorKeymap, type KeyJobs, type KeymapState } from "./useEditorKeymap";

let did: [string, boolean][];
let root: Root;
const box = () => document.getElementById("box") as HTMLInputElement;

const jobs = new Proxy({} as KeyJobs, {
  get: (_, name: string) => (big: boolean) => did.push([name, big]),
});
function Harness(state: KeymapState) {
  useEditorKeymap(jobs, state);
  return <input id="box" />;
}
const show = (over: Partial<KeymapState> = {}) =>
  act(() => root.render(<Harness hasSel modalOpen={false} shortcutsOpen={false} {...over} />));
const press = (key: string, over: KeyboardEventInit = {}) => {
  const e = new KeyboardEvent("keydown", { key, cancelable: true, bubbles: true, ...over });
  (document.activeElement ?? window).dispatchEvent(e);
  return e.defaultPrevented;
};

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  did = [];
  const at = document.createElement("div");
  document.body.replaceChildren(at);
  root = createRoot(at);
});
afterEach(() => act(() => root.unmount()));

describe("useEditorKeymap", () => {
  it("does the job of the key and keeps the browser out of it", () => {
    show();
    expect(press("s")).toBe(true);
    expect(press("ArrowRight", { shiftKey: true })).toBe(true);
    expect(press("a", { ctrlKey: true })).toBe(true);
    expect(did).toEqual([
      ["split", false],
      ["forward", true],
      ["all", false],
    ]);
  });
  it("leaves other keys and a text box alone", () => {
    show();
    expect(press("q")).toBe(false);
    act(() => box().focus());
    expect(press("a", { ctrlKey: true })).toBe(false);
    expect(did).toEqual([]);
  });
  it("follows what is picked and whether a dialog is open", () => {
    show({ hasSel: false });
    press("Delete");
    show({ modalOpen: true });
    press("Delete");
    expect(did).toEqual([]);
    show();
    press("Delete");
    expect(did).toEqual([["delete", false]]);
  });
});
