// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc, EditOp, LayoutSeg } from "../../../shared/edit";
import { DEFAULT_APPEARANCE } from "../../../hud/preferences/appearanceFields";
import { MenuHost } from "../../menu/MenuHost";
import { DOC, editsFor } from "../../shell/shellFixture";
import { LayoutPanel } from "./LayoutPanel";

vi.mock("../../../shared/ipc", async (all) => ({
  ...(await all<object>()),
  getSettings: () => Promise.resolve({ layout_presets: [] }),
  setSettings: () => Promise.resolve(),
}));

const SEG = { id: "l1", start_ms: 0, end_ms: 4000, layout: "presenter" } as LayoutSeg;
const make = (layout: LayoutSeg[]) =>
  ({ ...DOC, layout, settings: { ...DOC.settings, appearance: DEFAULT_APPEARANCE } }) as EditDoc;

let root: Root, at: HTMLDivElement;
let ops: EditOp[];
const pick = vi.fn();

const show = (layout: LayoutSeg[], hasWebcam = true) =>
  act(async () => {
    const doc = make(layout);
    const apply = async (op: EditOp) => {
      ops.push(op);
      return doc;
    };
    root.render(
      <MenuHost>
        <LayoutPanel
          doc={doc}
          presets={null}
          hasWebcam={hasWebcam}
          edits={editsFor(doc, { apply })}
          line={null}
          dur={5000}
          applyOp={apply}
          pick={pick}
          onSaveSettings={vi.fn()}
        />
      </MenuHost>,
    );
  });
const press = (name: string) =>
  act(async () =>
    [...at.querySelectorAll<HTMLButtonElement>("button")]
      .find((b) => b.ariaLabel === name || b.textContent === name)!
      .click(),
  );
const sliders = () => [...at.querySelectorAll(".e-slide")].map((s) => s.getAttribute("data-name"));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  ops = [];
  pick.mockClear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("lights the layout at the playhead", async () => {
  await show([SEG]);
  expect(at.querySelector('[aria-checked="true"]')?.textContent).toBe("Presenter");
  await show([]);
  expect(at.querySelector('[aria-checked="true"]')?.textContent).toBe("Corner");
});

it("changes the part at the playhead, and picks it only to arrange it by hand", async () => {
  await show([SEG]);
  await press("Side by side");
  expect(ops[0]).toMatchObject({ op: "batch", ops: [{ id: "l1", layout: "camera" }, { id: "l1" }] });
  expect(pick).not.toHaveBeenCalled();
  await press("Arrange by hand");
  expect(pick).toHaveBeenCalledWith(["l1"]);
});

it("fills the empty part at the playhead, unless it already looks like that", async () => {
  await show([]);
  await press("Corner");
  expect(ops).toEqual([]);
  await press("Camera only");
  expect(ops[0]).toMatchObject({ op: "add_layout_seg", at_ms: 0, dur_ms: 5000, layout: "camera_only" });
});

it("shows only the sizes the layout has", async () => {
  await show([]);
  expect(sliders()).toEqual(["Screen size", "Camera size", "Padding", "Corners"]);
  await show([SEG]);
  expect(sliders()).toEqual(["Padding", "Corners"]);
});

it("shows only the screen sizes without a webcam", async () => {
  await show([], false);
  expect(at.querySelector('[role="radiogroup"]')).toBeNull();
  expect(sliders()).toEqual(["Screen size", "Padding", "Corners"]);
});
