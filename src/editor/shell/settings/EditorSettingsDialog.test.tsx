// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { EditDoc } from "../../../shared/edit";
import { presetOf } from "../../motion/presets";
import type { SettingsAt } from "../../hooks/input/useEditorModals";
import { EditorSettingsDialog, ProjectSettings } from "./EditorSettingsDialog";
import { curvePath } from "./MovementFields";
import { DEFAULT_EXTRAS, DEFAULT_MOTION, DEFAULT_ZOOM } from "./projectDefaults";
import { clicksChoice, speedOf, speedPct } from "./ZoomFields";

const mirror = vi.hoisted(() => vi.fn(() => Promise.resolve()));
vi.mock("@tauri-apps/api/core", () => ({ invoke: () => new Promise(() => {}) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("./applyUi", () => ({ mirrorToApp: mirror }));

type Settings = EditDoc["settings"];
const settings = {
  ui: {
    theme: "dark",
    accent: [1, 2, 3],
    animated_brand: false,
    interface_effects: false,
    ai_choreography: true,
  },
  zoom: { ...DEFAULT_ZOOM, clicks: 3, cam_zoom_default: "hide", camera_shrink_min: 0.4 },
  motion: { ...DEFAULT_MOTION, preset: "bouncy", easing: "ease_in", easing_out: "ease_in" },
  cursor: { size: 2 },
} as unknown as Settings;

let root: Root, host: HTMLDivElement;
const save = vi.fn<(s: Settings) => void>();
const toAll = vi.fn();
const named = (name: string) =>
  [...host.querySelectorAll<HTMLElement>("button")].find(
    (b) => b.ariaLabel === name || b.textContent === name,
  )!;
const click = (name: string) => act(() => named(name).click());

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  localStorage.clear();
  host = document.body.appendChild(document.createElement("div"));
  root = createRoot(host);
  act(() => root.render(<ProjectSettings settings={settings} onSaveSettings={save} onApplyToAll={toAll} />));
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.clearAllMocks();
});

describe("ProjectSettings", () => {
  it("turns on zooms at the clicks for this project and for new recordings", () => {
    click("Zoom at my clicks when a recording opens");
    expect(save.mock.calls[0][0]).toEqual({ ...settings, zoom: { ...settings.zoom, auto_apply: true } });
    expect(mirror).toHaveBeenCalledWith({ zoom: { auto_apply: true } });
  });

  it("changes the theme here and in the app, and nothing else", () => {
    click("Light");
    expect(save.mock.calls[0][0]).toEqual({ ...settings, ui: { ...settings.ui, theme: "light" } });
    expect(mirror).toHaveBeenCalledWith({ ui: { theme: "light" } });
  });

  it("writes a movement whole, keeps it to this project, and spreads it on request", () => {
    click("Snappy");
    const { motion } = save.mock.calls[0][0];
    expect(motion.preset).toBe("snappy");
    expect(presetOf(motion.easing, motion.easing_out)).toBe("snappy");
    expect(mirror).not.toHaveBeenCalled();
    click("Use it on every move in this video");
    expect(toAll).toHaveBeenCalledTimes(1);
    expect(named("Every move uses it now")).toBeTruthy();
  });

  it("resets only what the sheet shows, keeping the theme and the other pages", () => {
    click("Reset these settings");
    expect(save.mock.calls[0][0]).toEqual({
      ...settings,
      ui: { ...settings.ui, ...DEFAULT_EXTRAS },
      zoom: { ...DEFAULT_ZOOM, camera_shrink_min: 0.4 },
      motion: DEFAULT_MOTION,
    });
    expect(mirror).toHaveBeenCalledWith({
      ui: { accent: DEFAULT_EXTRAS.accent },
      zoom: { auto_apply: false },
    });
  });
});

describe("the settings window", () => {
  const pages = () => document.querySelector('nav [aria-current="page"]')?.textContent;
  const at = (page: SettingsAt) =>
    act(async () =>
      root.render(
        <EditorSettingsDialog
          at={page}
          settings={settings}
          onSaveSettings={save}
          onApplyToAll={toAll}
          onClose={() => {}}
        />,
      ),
    );

  it("opens on the page it was asked for, and keeps it while it closes", async () => {
    await at("models");
    expect(pages()).toBe("AI models");
    await at("");
    await at("voices");
    expect(pages()).toBe("Pictures and voices");
    await at("all");
    expect(pages()).toBe("General");
  });

  it("goes from page to page", async () => {
    await at("all");
    await act(async () => document.querySelectorAll<HTMLElement>("nav button")[3].click());
    expect(pages()).toBe("AI models");
    expect(document.body.textContent).not.toContain("Reset these settings");
  });
});

describe("the numbers behind the rows", () => {
  it("keeps three clicks as three", () => {
    expect([0, 1, 2, 3, 5].map(clicksChoice)).toEqual(["1", "1", "2", "3", "3"]);
  });

  it("reads the follow speed as a percentage and back without drift", () => {
    expect([speedPct(0.04), speedPct(0.3)]).toEqual([0, 100]);
    for (const pct of [0, 1, 23, 50, 77, 100]) expect(speedPct(speedOf(pct))).toBe(pct);
  });

  it("draws a movement from the bottom left to the top right", () => {
    expect(curvePath("linear").startsWith("M2 30.0L")).toBe(true);
    expect(curvePath("linear").endsWith("L54 10.0")).toBe(true);
  });
});
