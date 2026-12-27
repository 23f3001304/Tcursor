// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { GRAPHIC_GROUPS, GRAPHICS, STYLES } from "../../../shared/art/ready";
import type { EditOp } from "../../../shared/edit";
import type { Asset } from "../../../shared/ipc/graphics";
import { MenuHost } from "../../menu/MenuHost";
import { DOC, editsFor, shellProps } from "../../shell/shellFixture";
import { GraphicsPanel } from "./GraphicsPanel";
import { aboutAsset } from "./yours/aboutAsset";

let mine: Asset[];
let files: string[] | null;
const asked: string[] = [];
const asset = (id: string, name: string, over: Partial<Asset> = {}): Asset => ({
  ...{ id, name, kind: "picture", size: [100, 100], frames: 1, fps: 0, parts: [], moves: [] },
  ...{ from: "", added_ms: 0, thumb: null },
  ...over,
});
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: async () => files }));
vi.mock("../../../shared/ipc", async (all) => ({
  ...(await all<object>()),
  lookStills: async (_f: string, _t: number, looks: string[]) => (asked.push(...looks), []),
}));
vi.mock("../../../shared/ipc/graphics", async (all) => ({
  ...(await all<object>()),
  assetList: async () => mine,
  assetAdd: async (path: string) => {
    if (path.endsWith(".txt")) return Promise.reject("A text file is no picture.");
    return asset(path, path.replace(/^.*\/|\.\w+$/g, ""));
  },
  assetDrop: async (all: File[]) => ({
    assets: all
      .filter((f) => !f.name.endsWith(".txt"))
      .map((f) => asset(f.name, f.name.replace(/\.\w+$/, ""))),
    missed: all.some((f) => f.name.endsWith(".txt")) ? "A text file is no picture." : null,
  }),
  assetRename: async (id: string, name: string) => ({ ...mine.find((a) => a.id === id)!, name }),
  assetRemove: async () => {},
}));

let root: Root, at: HTMLDivElement;
let ops: EditOp[];
const focusWords = vi.fn();
const all = (what: string) => [...document.querySelectorAll<HTMLElement>(what)];
const names = (group: string) => all(`[aria-label="${group}"] .e-card-name`).map((n) => n.textContent);
const own = () => all(".e-asset button > span:last-child").map((n) => n.firstChild!.textContent);
const button = (name: string) =>
  all("button, [role^=menuitem]")
    .reverse()
    .find((b) => (b.ariaLabel ?? b.querySelector(".e-card-name")?.textContent ?? b.textContent) === name)!;
const press = (name: string) => act(async () => button(name).click());
const write = (field: string, text: string) =>
  act(async () => {
    const el = document.querySelector<HTMLInputElement>(`[aria-label="${field}"]`)!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, text);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
const show = () =>
  act(async () => {
    const edits = editsFor(DOC, { apply: async (op) => (ops.push(op), DOC) });
    root.render(
      <MenuHost>
        <GraphicsPanel p={shellProps({ doc: DOC, edits, focusWords })} />
      </MenuHost>,
    );
  });

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  localStorage.clear();
  focusWords.mockClear();
  [ops, files, mine] = [[], null, [asset("m", "Mascot"), asset("r", "Rocket")]];
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

describe("the graphics page", () => {
  it("shows every ready-made one on one page, by group, each with its use", async () => {
    await show();
    expect(all("h3").map((h) => h.firstChild!.textContent)).toEqual([
      ...["Yours", "Style"],
      ...GRAPHIC_GROUPS.map((g) => g.name),
    ]);
    for (const g of GRAPHIC_GROUPS)
      expect(names(g.name)).toEqual(GRAPHICS.filter((o) => o.group === g.key).map((o) => o.name));
    expect(at.textContent).toContain(GRAPHICS[0].say);
  });

  it("adds one in the style that was chosen last, and remembers that style", async () => {
    await show();
    const [, , third] = STYLES;
    await press(third.name);
    await act(() => new Promise((done) => setTimeout(done, 60)));
    expect(asked).toContain(`graphic/bars/${third.key}`);
    await press("Bars");
    expect(ops[0]).toMatchObject({
      op: "add_look",
      look: "graphic",
      art: { like: "bars", style: third.key },
    });
    act(() => root.render(null));
    await show();
    expect(button(third.name).ariaChecked ?? button(third.name).getAttribute("aria-checked")).toBe("true");
  });

  it("finds ready-made ones and the user's own by name", async () => {
    await show();
    await write("Find a graphic", "rocket");
    expect(names("Found")).toEqual(["Rocket"]);
    await write("Find a graphic", "nothing like it");
    expect(at.textContent).toContain("No graphic by that name.");
  });
});

describe("what the user brings", () => {
  it("says what can be added while there is nothing", async () => {
    mine = [];
    await show();
    expect(at.querySelector('[data-shelf="yours"]')!.textContent).toContain(
      "characters, logos, photos, GIFs",
    );
  });

  it("is added to the video as it is, without a style of the page", async () => {
    await show();
    await act(async () => all(".e-asset button")[0].click());
    expect(ops[0]).toMatchObject({ op: "add_look", look: "graphic", art: { like: "m" } });
    expect(JSON.stringify(ops)).not.toContain("style");
  });

  it("takes files from the desktop, and says why one was left out", async () => {
    vi.stubGlobal("matchMedia", () => ({ matches: true }));
    const went = (Element.prototype.scrollIntoView = vi.fn());
    await show();
    const page = at.querySelector<HTMLElement>(".e-graphics")!;
    const over = async (type: string, names: [string, string][]) => {
      const e = new Event(type, { bubbles: true, cancelable: true });
      const held = names.map(([name, text]) => new File([text], name));
      Object.assign(e, { dataTransfer: { types: ["Files"], files: held, dropEffect: "none" } });
      await act(async () => void page.dispatchEvent(e));
      return e.defaultPrevented;
    };
    expect(await over("dragover", [])).toBe(true);
    expect(page.textContent).toContain("Drop to add");
    await over("drop", [
      ["chair.obj", "v 0 0 0"],
      ["Notes.txt", "hello"],
      ["Folder", ""],
    ]);
    expect(went).toHaveBeenCalled();
    expect(own()).toEqual(["chair", "Mascot", "Rocket"]);
    expect(page.textContent).not.toContain("Drop to add");
    expect(at.querySelector('[role="alert"]')!.textContent).toBe("A text file is no picture.");
    await over("drop", [["Folder", ""]]);
    expect(at.querySelector('[role="alert"]')!.textContent).toContain("Folders");
  });

  it("takes several files, and one that does not work keeps no other out", async () => {
    files = ["C:/a/Notes.txt", "C:/a/Logo.png"];
    await show();
    await press("Add files");
    expect(own()).toEqual(["Logo", "Mascot", "Rocket"]);
    expect(at.querySelector('[role="alert"]')!.textContent).toBe("A text file is no picture.");
  });

  it("gets another name, but not one that is taken", async () => {
    await show();
    await press("More for Mascot");
    await press("Rename");
    await write("Name for this asset", "Rocket");
    await press("Save");
    expect(own()).toEqual(["Rocket"]);
    await write("Name for this asset", "Fox");
    await press("Save");
    expect(own()).toEqual(["Fox", "Rocket"]);
  });

  it("is removed only after the consequence was read", async () => {
    await show();
    await press("More for Mascot");
    await press("Remove");
    expect(document.body.textContent).toContain("Videos that already use it have their own copy");
    expect(own()).toHaveLength(2);
    await press("Remove");
    expect(own()).toEqual(["Rocket"]);
  });

  it("says what there is in it to work with", () => {
    expect(aboutAsset(asset("a", "A", { kind: "moving", frames: 48, fps: 24 }))).toBe(
      "Moving picture, 2.0 s",
    );
    expect(aboutAsset(asset("a", "A", { kind: "drawing", parts: ["wing"] }))).toBe("Drawing, 1 part");
    expect(aboutAsset(asset("a", "A", { kind: "model", parts: ["a", "b"], moves: ["wave"] }))).toBe(
      "3D model, 2 parts, 1 movement",
    );
  });
});
