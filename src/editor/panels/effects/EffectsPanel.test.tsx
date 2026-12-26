// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { DEFAULT_APPEARANCE } from "../../../hud/preferences/appearanceFields";
import { DOC, editsFor, shellProps } from "../../shell/shellFixture";
import { EffectsPanel } from "./EffectsPanel";
import { NO_GRADE } from "./LookFields";

const doc = {
  ...DOC,
  settings: {
    ...DOC.settings,
    appearance: DEFAULT_APPEARANCE,
    grade: NO_GRADE,
    clickfx: { spotlight: false },
  },
} as unknown as EditDoc;

let root: Root, at: HTMLDivElement;
let ops: EditOp[];
const save = vi.fn<(s: EditDoc["settings"]) => void>();

const press = (name: string) =>
  act(async () =>
    [...at.querySelectorAll<HTMLButtonElement>("button")]
      .find((b) => b.ariaLabel === name || b.querySelector(".e-card-name")?.textContent === name)!
      .click(),
  );

beforeEach(async () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  localStorage.clear();
  ops = [];
  save.mockClear();
  const edits = editsFor(doc, {
    apply: async (op) => {
      ops.push(op);
      return doc;
    },
  });
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  await act(async () =>
    root.render(<EffectsPanel p={shellProps({ doc, edits, saveDocSettings: save })} picture="none" />),
  );
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("shows every effect by name", () => {
  const names = [...at.querySelectorAll('[aria-label="Effects"] .e-card-name')].map((n) => n.textContent);
  expect(names).toEqual([
    "Zoom",
    "Title",
    "Lower third",
    "Big number",
    "Callout",
    "Highlight",
    "Spotlight",
    "Blur",
    "Pixelate",
  ]);
});

it("adds the one you click at the playhead", async () => {
  await press("Blur");
  expect(ops[0]).toMatchObject({ op: "add_effect", kind: "blur", start_ms: 0 });
});

it("speeds up or cuts out the part at the playhead", async () => {
  await press("Speed up");
  await press("Cut a piece");
  expect(ops).toMatchObject([
    { op: "set_speed", start_ms: 0, factor: 2 },
    { op: "add_cut", start_ms: 0 },
  ]);
});

it("keeps the spotlight on for the whole video", async () => {
  await press("Spotlight all the time");
  expect(save.mock.calls[0][0].clickfx.spotlight).toBe(true);
});

it("shows the nine colour looks without opening anything, and sets a look whole", async () => {
  expect(at.querySelectorAll('[aria-label="Colour look"] [role="radio"]')).toHaveLength(9);
  await press("Cinematic");
  expect(save.mock.calls[0][0].grade).toEqual({
    preset: "cinematic",
    exposure: 0,
    contrast: 1.12,
    vignette: 0.28,
  });
});
