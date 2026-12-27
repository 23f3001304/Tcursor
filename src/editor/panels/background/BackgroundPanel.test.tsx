// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import type { BackgroundThumb } from "../../../shared/ipc";
import { DOC as FIXTURE } from "../../shell/shellFixture";
import { DEFAULT_BG, FRAMES } from "./backgroundPresets";
import { NO_GRADE } from "../effects/LookFields";

const thumb = (id: string, group: string): BackgroundThumb => ({
  id,
  name: id,
  kind: "mesh",
  group,
  png_base64: "AAA",
});
const THUMBS = [
  ...["Amber", "Paper", "Rose", "Moss"].map((n) => thumb(n, "Ribbons")),
  ...["Citrus", "Plum", "Slate"].map((n) => thumb(n, "Folds")),
  ...["Dunes", "Lake", "Peak"].map((n) => thumb(n, "Scenic")),
];
vi.mock("../../../shared/ipc", () => ({
  backgroundThumbs: () => Promise.resolve(THUMBS),
  importBackgroundAsset: () => Promise.resolve(null),
  removeBackgroundAsset: () => Promise.resolve(),
  fileSrc: (p: string) => p,
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: () => Promise.resolve(null) }));
const { BackgroundPanel } = await import("./BackgroundPanel");

const { settings } = FIXTURE;
const APPEARANCE = { screen: { pad: 0.2, screen_radius: 0.05 } } as EditDoc["settings"]["appearance"];
const DOC: EditDoc = {
  ...FIXTURE,
  settings: {
    ...settings,
    appearance: APPEARANCE,
    grade: NO_GRADE,
    background: { ...DEFAULT_BG, mesh: "Amber" },
  },
};
const withBg = (patch: object): EditDoc => ({
  ...DOC,
  settings: { ...DOC.settings, background: { ...DOC.settings.background, ...patch } },
});

let root: Root, at: HTMLDivElement;
let saved: EditDoc["settings"][];

const show = (doc: EditDoc = DOC) =>
  act(async () =>
    root.render(
      <BackgroundPanel folder="C:\\rec" doc={doc} wallpaper="none" onSaveSettings={(s) => saved.push(s)} />,
    ),
  );
const group = (name: string) => at.querySelector<HTMLElement>(`[role="radiogroup"][aria-label="${name}"]`)!;
const names = (name: string) =>
  [...group(name).querySelectorAll('[role="radio"]')].map(
    (b) => b.getAttribute("aria-label") ?? b.textContent,
  );
const chosen = () =>
  [...at.querySelectorAll('.e-cards [aria-checked="true"]')].map(
    (b) => b.getAttribute("aria-label") ?? b.textContent,
  );
const press = (text: string) =>
  act(async () => {
    const all = [...at.querySelectorAll<HTMLButtonElement>("button")];
    all.find((b) => b.textContent === text || b.getAttribute("aria-label") === text)!.click();
  });

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  saved = [];
  localStorage.clear();
  at = document.createElement("div");
  document.body.replaceChildren(at);
  root = createRoot(at);
});
afterEach(() => act(() => root.unmount()));

describe("the wallpapers", () => {
  it("starts with eight that differ, and shows every one in its group when asked", async () => {
    await show();
    expect(names("Wallpaper")).toHaveLength(8);
    expect(names("Wallpaper").slice(0, 3)).toEqual(["Classic", "Citrus", "Dunes"]);
    await press("All 11 wallpapers");
    expect(names("Wallpaper: Ribbons")).toEqual(["Classic", "Amber", "Paper", "Rose", "Moss"]);
    expect(names("Wallpaper: Scenic")).toEqual(["Dunes", "Lake", "Peak"]);
  });
  it("keeps the chosen one in sight even when it is not among the first eight", async () => {
    await show(withBg({ mesh: "Peak" }));
    expect(names("Wallpaper")).toContain("Peak");
    expect(chosen()).toContain("Peak");
  });
  it("changes only the wallpaper", async () => {
    await show(withBg({ blur: 0.4 }));
    await press("Dunes");
    expect(saved).toHaveLength(1);
    expect(saved[0].background).toEqual({
      ...DOC.settings.background,
      blur: 0.4,
      kind: "mesh",
      mesh: "Dunes",
    });
  });
});

describe("a plain colour", () => {
  it("opens on Colour when the background is one, and saves the one picked", async () => {
    await show(withBg({ kind: "solid", solid: [16, 18, 24] }));
    expect(chosen()).toContain("Ink");
    await press("Paper");
    expect(saved[0].background).toMatchObject({ kind: "solid", solid: [244, 241, 234] });
  });
});

describe("the frame", () => {
  it("sets the space around the picture and its corners in one step", async () => {
    await show();
    await press("Floating");
    expect(saved).toHaveLength(1);
    expect(saved[0].appearance.screen).toMatchObject({ pad: 0.07, screen_radius: 0.022 });
  });
});

describe("the brightness", () => {
  const slide = (name: string, k: string) =>
    act(() => {
      const el = at.querySelector(`[role="slider"][aria-label="${name}"]`)!;
      el.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true }));
    });

  it("belongs to every layer by itself, and the background's can go both ways", async () => {
    await show(withBg({ dim: 0.25 }));
    await slide("Video", "ArrowLeft");
    await slide("Background", "ArrowRight");
    await slide("Background", "End");
    expect(saved[0].light).toEqual({ window: 0.99, camera: 1 });
    expect(saved[1].background.dim).toBeCloseTo(0.24);
    expect(saved[2].background.dim).toBe(-1);
  });

  it("has no webcam to change when there is none", async () => {
    await show();
    expect(at.querySelector('[role="slider"][aria-label="Webcam"]')).toBeNull();
  });
});

describe("Fine-tune", () => {
  it("resets the whole page but keeps your own picture", async () => {
    await show(withBg({ dim: 0.5, asset: "bg/mine.png" }));
    await press("Fine-tune");
    await press("Reset background");
    expect(saved[0].background).toEqual({ ...DEFAULT_BG, asset: "bg/mine.png" });
    expect(saved[0].grade.preset).toBe("none");
    expect(saved[0].appearance.screen.pad).toBe(FRAMES[1].pad);
  });
});
