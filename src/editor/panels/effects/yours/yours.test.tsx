// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DEFAULT_APPEARANCE } from "../../../../hud/preferences/appearanceFields";
import type { OwnEffect } from "../../../../hud/settings/settings";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import { GROUPS, LOOKS } from "../../../../shared/looks/catalog";
import { onWords } from "../../../../shared/made/made";
import { madeOf, READY, READY_GROUPS, readyOf } from "../../../../shared/made/recipes";
import { readDisclosure, writeDisclosure } from "../../../controls/Controls";
import { FORMULAS } from "../../../inspectors/made/formulas/model/keys";
import { MenuHost } from "../../../menu/MenuHost";
import { DOC, editsFor, shellProps } from "../../../shell/shellFixture";
import { EffectsPanel } from "../EffectsPanel";
import { NO_GRADE } from "../LookFields";

const settings = { ...DOC.settings, appearance: DEFAULT_APPEARANCE, grade: NO_GRADE };
const doc = { ...DOC, settings: { ...settings, clickfx: { spotlight: false } } } as unknown as EditDoc;

let app: { own_effects?: OwnEffect[] };
vi.mock("../../../../shared/ipc", async (real) => ({
  ...(await real<object>()),
  lookStills: async () => [],
  getSettings: () => Promise.resolve(app),
  setSettings: async (s: typeof app) => void (app = s),
}));

let root: Root, at: HTMLDivElement;
let ops: EditOp[];
const ask = vi.fn();
const all = (what: string) => [...document.querySelectorAll<HTMLElement>(what)];
const names = (group: string) => all(`[aria-label="${group}"] .e-card-name`).map((n) => n.textContent);
const button = (name: string) =>
  all("button, [role^=menuitem]")
    .reverse()
    .find((b) => (b.ariaLabel ?? b.textContent) === name)!;
const press = (name: string) => act(async () => button(name).click());
const write = (field: string, text: string) =>
  act(async () => {
    const el = document.querySelector<HTMLInputElement>(`[aria-label="${field}"]`)!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });

beforeEach(async () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  localStorage.clear();
  const kept = {
    id: "oe1",
    name: "Big dive",
    secs: 1.2,
    made: { ...madeOf(readyOf("dive")!), name: "Big dive" },
  };
  [app, ops] = [{ own_effects: [kept] }, []];
  ask.mockClear();
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  const apply = async (op: EditOp) => (ops.push(op), doc);
  const p = shellProps({ doc, edits: editsFor(doc, { apply }), plan: { ...shellProps({}).plan, ask } });
  await act(async () =>
    root.render(
      <MenuHost>
        <EffectsPanel p={p} picture="none" />
      </MenuHost>,
    ),
  );
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

describe("the studio", () => {
  it("holds every ready-made effect, by group", async () => {
    const heads = (shelf: string) => all(`[data-shelf="${shelf}"] h4`).map((h) => h.textContent);
    const words = READY.filter((r) => onWords(madeOf(r)));
    const groupsOf = (list: typeof words) =>
      READY_GROUPS.filter((g) => list.some((r) => r.group === g.key)).map((g) => g.name);
    expect(heads("studio")).toEqual(groupsOf(READY.filter((r) => !words.includes(r))));
    expect(heads("words")).toEqual(expect.arrayContaining(groupsOf(words)));
    for (const g of READY_GROUPS)
      expect(names(g.name)).toEqual(
        expect.arrayContaining(READY.filter((r) => r.group === g.key).map((r) => r.name)),
      );
    await press("Dive");
    await press("Ring of words");
    expect(ops).toMatchObject([
      { op: "add_look", look: "made-cut", made: { like: "dive" } },
      { op: "add_look", look: "free-text", made: { like: "ring-of-words" } },
    ]);
  });

  it("does not show the plain effects that one of your own begins with", () => {
    const plain = LOOKS.filter((e) => e.group === "own").map((e) => e.name);
    const shown = GROUPS.flatMap((g) => (g.key === "own" ? [] : names(g.name)));
    expect(plain.filter((name) => shown.includes(name))).toEqual([]);
  });
});

describe("yours", () => {
  it("asks the AI for an effect in plain words", async () => {
    expect(button("Ask for it").hasAttribute("disabled")).toBe(true);
    await write("Describe a new effect", "Letters that drip");
    await press("Ask for it");
    expect(ask).toHaveBeenCalledWith("Make a new effect: Letters that drip");
  });

  it("begins with a simple one by hand, with its formulas open", async () => {
    writeDisclosure(FORMULAS, false);
    for (const name of ["On the picture", "On the window", "As a change", "In space"]) await press(name);
    const looks = ops.map((o) => (o.op === "add_look" ? [o.look, o.made] : o.op));
    expect(looks).toEqual(["picture", "window", "cut", "space"].map((on) => [`made-${on}`, undefined]));
    expect(readDisclosure(FORMULAS)).toBe(true);
  });

  it("adds a kept one just as it was kept", async () => {
    await press("Big dive");
    const len = ops[0].op === "add_look" && ops[0].end_ms - ops[0].start_ms;
    expect(ops[0]).toMatchObject({ look: "made-cut", made: { name: "Big dive", parts: expect.any(Array) } });
    expect(len).toBe(1200);
  });

  it("renames and deletes one", async () => {
    await press("More for Big dive");
    await press("Rename");
    await write("Name for this effect", "Deep dive");
    await press("Save");
    expect(app.own_effects).toMatchObject([{ name: "Deep dive", made: { name: "Deep dive" } }]);
    await press("More for Deep dive");
    await press("Delete");
    expect(app.own_effects).toEqual([]);
    expect(at.textContent).toContain("Keep an effect on its page");
  });

  it("are found by what they are called", async () => {
    await write("Find an effect", "big dive");
    expect(names("Found")[0]).toBe("Big dive");
  });
});
