// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { GROUPS, inGroup, MIXES } from "../../../shared/looks/catalog";
import { look } from "../../../shared/looks/look.fixture";
import { MOTION_GROUPS, TEXTS } from "../../../shared/words/recipes";
import { FREE_TEXT } from "../../../shared/words/words";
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

vi.mock("../../../shared/ipc", async (real) => ({
  ...(await real<typeof import("../../../shared/ipc")>()),
  lookStills: async () => [],
}));

const names = (group: string) =>
  [...at.querySelectorAll(`[aria-label="${group}"] .e-card-name`)].map((n) => n.textContent);
const goTo = (tab: string) =>
  act(() =>
    [...at.querySelectorAll<HTMLElement>('[aria-label="Kinds of effects"] button')]
      .find((b) => b.textContent === tab)!
      .click(),
  );
const show = async (d: EditDoc = doc, more: Partial<Parameters<typeof shellProps>[0]> = {}) => {
  const edits = editsFor(d, {
    apply: async (op) => {
      ops.push(op);
      return d;
    },
  });
  const p = shellProps({ doc: d, edits, saveDocSettings: save, ...more });
  await act(async () => root.render(<EffectsPanel p={p} picture="none" />));
};
const find = (text: string) =>
  act(() => {
    const field = at.querySelector<HTMLInputElement>('[aria-label="Find an effect"]')!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, text);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });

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
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  await show();
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("keeps the four older effects with the ones that point something out", async () => {
  goTo("Basics");
  expect(names("Basics")).toEqual(["Zoom", "Text"]);
  expect(names("Time")).toEqual(["Speed up", "Cut a piece", "Cut silence"]);
  goTo("Point out");
  expect(names("Point out").slice(0, 5)).toEqual(["Highlight", "Spotlight", "Blur", "Pixelate", "Circle"]);
  expect(names("Basics")).toEqual([]);
});

it("has a tab for every group and the mixes, and shows all of each", () => {
  for (const g of GROUPS.filter((o) => o.key !== "words" && o.key !== "own")) {
    goTo(g.name);
    expect(names(g.name)).toEqual(expect.arrayContaining(inGroup(g.key).map((e) => e.name)));
  }
  goTo("Mixes");
  expect(names("Mixes")).toEqual(MIXES.map((m) => m.name));
});

it("shows the ready texts by kind, and the older word effects after them", async () => {
  goTo("Words");
  const heads = [...at.querySelectorAll("h3")].map((h) => h.textContent);
  const kinds = MOTION_GROUPS.filter((g) => TEXTS.some((t) => t.group === g.key)).map((g) => g.name);
  expect(heads).toEqual([...kinds, "More word effects"]);
  expect(names("Calm")).toEqual(TEXTS.filter((t) => t.group === "calm").map((t) => t.name));
  expect(names("More word effects")).toEqual(
    inGroup("words").flatMap((e) => (e.key === FREE_TEXT ? [] : e.name)),
  );
  await press("Open wide");
  expect(ops[0]).toMatchObject({ op: "add_look", look: FREE_TEXT, words: { like: "open-wide" } });
});

it("remembers the tab", async () => {
  goTo("Light");
  await act(async () => root.render(null));
  await show();
  expect(names("Light")).toHaveLength(inGroup("light").length);
});

describe("the search", () => {
  it("looks in every tab at once and says where each one lives", () => {
    find("glass");
    expect(names("Found").slice(0, 3)).toEqual(["Glass panel", "Glass letters", "Glass block"]);
    const under = [...at.querySelectorAll('[aria-label="Found"] small')].map((n) => n.textContent);
    expect(under.slice(0, 3)).toEqual(["Studio", "Studio", "Depth"]);
    expect(at.querySelector('[aria-label="Kinds of effects"]')).toBeNull();
  });

  it("finds a ready text by its name and by what it says", () => {
    find("paper poster");
    expect(names("Found")[0]).toBe("Paper poster");
    find("narrow letters");
    expect(names("Found")).toContain("Open wide");
  });

  it("finds the tools for time, and says so when there is nothing", async () => {
    find("silence");
    expect(names("Found")).toEqual(["Cut silence"]);
    find("qqq");
    expect(at.textContent).toContain("No effect by that name");
    await act(async () => at.querySelector<HTMLElement>('[aria-label="Clear"]')!.click());
    expect(names("Changes").length).toBeGreaterThan(5);
  });
});

describe("what is on for the whole video", () => {
  const on = { ...doc, looks: [look("a", "sunlight", 0, 9, { whole: true }), look("b", "tilt", 0, 9)] };

  it("is listed at the top, can be picked and turned off", async () => {
    const pick = vi.fn();
    await show(on, { picks: { ...shellProps({}).picks, pick } });
    const list = at.querySelector('.e-ons[aria-label="On for the whole video"]')!;
    expect(list.textContent).toBe("Sunlight");
    await act(async () => list.querySelector<HTMLElement>('[title="Change Sunlight"]')!.click());
    expect(pick).toHaveBeenCalledWith(["a"]);
    await press("Turn off Sunlight");
    expect(ops).toMatchObject([{ op: "remove_look", id: "a" }]);
  });

  it("is marked on its card", async () => {
    await show(on);
    goTo("Light");
    const lit = [...at.querySelectorAll('[aria-label="Light"] [aria-pressed="true"] .e-card-name')];
    expect(lit.map((n) => n.textContent)).toEqual(["Sunlight"]);
  });

  it("is not there while nothing is on", () => {
    expect(at.textContent).not.toContain("On for the whole video");
  });
});

it("adds a new effect with a click", async () => {
  goTo("Depth");
  await press("Tilt");
  expect(ops[0]).toMatchObject({ op: "add_look", look: "tilt", start_ms: 0, layer: 0 });
});

it("adds the one you click at the playhead", async () => {
  goTo("Point out");
  await press("Blur");
  expect(ops[0]).toMatchObject({ op: "add_effect", kind: "blur", start_ms: 0 });
});

it("speeds up or cuts out the part at the playhead", async () => {
  goTo("Basics");
  await press("Speed up");
  await press("Cut a piece");
  expect(ops).toMatchObject([
    { op: "set_speed", start_ms: 0, factor: 2 },
    { op: "add_cut", start_ms: 0 },
  ]);
});

it("keeps the spotlight on for the whole video", async () => {
  goTo("Point out");
  await press("Spotlight all the time");
  expect(save.mock.calls[0][0].clickfx.spotlight).toBe(true);
});

it("shows the nine colour looks without opening anything, and sets a look whole", async () => {
  goTo("Basics");
  expect(at.querySelectorAll('[aria-label="Colour look"] [role="radio"]')).toHaveLength(9);
  await press("Cinematic");
  expect(save.mock.calls[0][0].grade).toEqual({
    preset: "cinematic",
    exposure: 0,
    contrast: 1.12,
    vignette: 0.28,
  });
});
