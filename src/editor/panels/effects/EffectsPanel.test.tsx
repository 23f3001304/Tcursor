// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { GROUPS, inGroup, MIXES } from "../../../shared/looks/catalog";
import { look } from "../../../shared/looks/look.fixture";
import { MOTION_GROUPS, TEXTS } from "../../../shared/words/recipes";
import { GRAPHIC } from "../../../shared/art/ready";
import { FREE_TEXT } from "../../../shared/words/words";
import { DEFAULT_APPEARANCE } from "../../../hud/preferences/appearanceFields";
import { DOC, editsFor, shellProps } from "../../shell/shellFixture";
import { EffectsPanel } from "./EffectsPanel";
import { NO_GRADE } from "./LookFields";
import { SHELVES } from "./shelves/shelves";
import { beginAt } from "./shelves/useShelves";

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
  expect(names("Basics")).toEqual(["Zoom", "Text", "Speed up", "Cut a piece", "Cut silence"]);
  expect(names("Point out").slice(0, 5)).toEqual(["Highlight", "Spotlight", "Blur", "Pixelate", "Circle"]);
});

it("shows every effect there is on one page, under the name of its group", () => {
  for (const g of GROUPS.filter((o) => o.key !== "words" && o.key !== "own")) {
    expect(names(g.name)).toEqual(expect.arrayContaining(inGroup(g.key).map((e) => e.name)));
  }
  expect(names("Mixes")).toEqual(MIXES.map((m) => m.name));
});

it("shows the ready texts by kind, and the older word effects after them", async () => {
  const heads = [...at.querySelectorAll('[data-shelf="words"] h4')].map((h) => h.textContent);
  const kinds = MOTION_GROUPS.filter((g) => TEXTS.some((t) => t.group === g.key)).map((g) => g.name);
  expect(heads).toEqual([...kinds, "More word effects"]);
  expect(names("Calm")).toEqual(TEXTS.filter((t) => t.group === "calm").map((t) => t.name));
  expect(names("More word effects")).toEqual(
    inGroup("words").flatMap((e) => ([FREE_TEXT, GRAPHIC].includes(e.key) ? [] : e.name)),
  );
  await press("Open wide");
  expect(ops[0]).toMatchObject({ op: "add_look", look: FREE_TEXT, words: { like: "open-wide" } });
});

describe("the way around", () => {
  const rolled = vi.fn();
  beforeEach(() => {
    rolled.mockClear();
    window.matchMedia ??= (() => ({ matches: false })) as unknown as typeof matchMedia;
    Element.prototype.scrollIntoView = function (this: Element) {
      rolled((this as HTMLElement).dataset.shelf);
    };
  });

  it("names every shelf with how much is on it, and rolls there", async () => {
    await press("Go to");
    const options = [...document.querySelectorAll<HTMLElement>('[role="option"]')];
    const starts = SHELVES.map((s, i) => options[i].textContent!.startsWith(s.label));
    expect(starts).toEqual(SHELVES.map(() => true));
    const light = options[SHELVES.findIndex((s) => s.value === "light")];
    expect(light.textContent).toBe(`Light${inGroup("light").length}`);
    await act(async () => light.click());
    expect(rolled).toHaveBeenLastCalledWith("light");
  });

  it("begins at the shelf that another page asked for, once", async () => {
    beginAt("clicks");
    await act(async () => root.render(null));
    await show();
    expect(rolled).toHaveBeenCalledWith("clicks");
    rolled.mockClear();
    await act(async () => root.render(null));
    await show();
    expect(rolled).not.toHaveBeenCalled();
  });
});

describe("the search", () => {
  it("looks on every shelf at once and says where each one lives", () => {
    find("glass");
    expect(names("Found").slice(0, 3)).toEqual(["Glass panel", "Glass letters", "Glass block"]);
    const under = [...at.querySelectorAll('[aria-label="Found"] small')].map((n) => n.textContent);
    expect(under.slice(0, 3)).toEqual(["Studio", "Studio", "Depth"]);
    expect(at.querySelector('[aria-label="Go to"]')).toBeNull();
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
    const lit = [...at.querySelectorAll('[aria-label="Light"] [aria-pressed="true"] .e-card-name')];
    expect(lit.map((n) => n.textContent)).toEqual(["Sunlight"]);
  });

  it("is not there while nothing is on", () => {
    expect(at.textContent).not.toContain("On for the whole video");
  });
});

it("adds a new effect with a click", async () => {
  await press("Tilt");
  expect(ops[0]).toMatchObject({ op: "add_look", look: "tilt", start_ms: 0, layer: 0 });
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
