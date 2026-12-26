// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { SoundPanel } from "./SoundPanel";

const settings = {
  audio_mic_volume: 1,
  audio_sys_volume: 0.5,
  audio_offset_ms: 0,
} as EditDoc["settings"];

afterEach(() => {
  document.body.innerHTML = "";
  localStorage.clear();
});

function show(mic: boolean, system: boolean): string {
  const host = document.body.appendChild(document.createElement("div"));
  act(() =>
    createRoot(host).render(<SoundPanel settings={settings} mic={mic} system={system} onChange={vi.fn()} />),
  );
  return host.textContent ?? "";
}

it("offers only the sounds the recording has", () => {
  expect(show(true, false)).toContain("Microphone");
  expect(show(true, false)).not.toContain("Computer");
  expect(show(false, true)).not.toContain("Microphone");
});

it("says so when there is no sound at all, and offers nothing to turn", () => {
  const text = show(false, false);
  expect(text).toContain("no sound");
  expect(text).not.toContain("Voice timing");
});

it("shows the voice timing without a click, because the page has the room", () => {
  expect(show(true, true)).toContain("Voice timing");
});
