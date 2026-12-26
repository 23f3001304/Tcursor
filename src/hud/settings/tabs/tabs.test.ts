import { describe, expect, it, vi } from "vitest";
import type { HotkeySettings } from "../settings";
import { delayWords } from "./GeneralTab";
import { chordFromEvent, clashOf } from "./KeysTab";
import { feelOf } from "./ZoomTab";
import { DEFAULT_ZOOM } from "../../../editor/shell/settings/projectDefaults";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(), convertFileSrc: (p: string) => p }));

const press = (key: string, held: Partial<Record<"ctrlKey" | "altKey" | "shiftKey", boolean>> = {}) => ({
  key,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...held,
});

describe("KeysTab", () => {
  it("reads a letter or a number with what is held", () => {
    expect(chordFromEvent(press("z", { ctrlKey: true, altKey: true }))).toBe("Ctrl+Alt+Z");
    expect(chordFromEvent(press("4", { shiftKey: true }))).toBe("Shift+4");
  });

  it("waits while only Ctrl is down, and refuses keys the recorder cannot listen for", () => {
    expect(chordFromEvent(press("Control", { ctrlKey: true }))).toBeNull();
    expect(chordFromEvent(press("F5"))).toBeNull();
  });

  it("names the other shortcut with the same keys", () => {
    const keys = { zoom_hold: "Ctrl+Alt+Z", spotlight_hold: "Ctrl+Alt+Z", video_fx_hold: "Ctrl+Alt+V" };
    expect(clashOf(keys as HotkeySettings, "zoom_hold")).toBe("Spotlight");
    expect(clashOf(keys as HotkeySettings, "video_fx_hold")).toBeNull();
  });
});

describe("ZoomTab", () => {
  it("knows a feel by its numbers, and none once one was changed by hand", () => {
    const subtle = { ...DEFAULT_ZOOM, target_scale: 1.6, smoothness: 0.16, hold_ms: 1800 };
    expect(feelOf(subtle)).toBe("subtle");
    expect(feelOf({ ...subtle, hold_ms: 1900 })).toBeNull();
  });
});

describe("GeneralTab", () => {
  it("says the microphone delay in words", () => {
    expect([0, 100, -40].map(delayWords)).toEqual(["In step", "100 ms later", "40 ms earlier"]);
  });
});
