// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { SOUNDS, STYLES } from "../../../shared/sound/catalog";
import { DOC, editsFor, shellProps } from "../../shell/shellFixture";
import { SoundPanel } from "./SoundPanel";

const { trySound } = vi.hoisted(() => ({ trySound: vi.fn() }));
vi.mock("../../../shared/ipc", async (all) => ({ ...(await all<object>()), trySound }));

const settings = { ...DOC.settings, audio_mic_volume: 1, audio_sys_volume: 0.5, audio_offset_ms: 0 };
const PEAKS = {} as never;
let root: Root, at: HTMLDivElement;
let ops: EditOp[];
const play = vi.fn();
const pause = vi.fn();

function show(mic: boolean, system: boolean, playing = false): string {
  const doc: EditDoc = { ...DOC, settings, trim: { in_ms: 0, out_ms: 0 } };
  const edits = editsFor(doc, { apply: async (op) => (ops.push(op), doc) });
  const sound = { mic: mic ? PEAKS : null, system: system ? PEAKS : null };
  act(() => root.render(<SoundPanel p={shellProps({ doc, edits, sound, playing, volume: 50 })} />));
  return at.textContent ?? "";
}
const button = (label: string) => at.querySelector<HTMLButtonElement>(`[aria-label="${label}"]`)!;
const press = (label: string) => act(async () => button(label).click());

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  ops = [];
  trySound.mockReset().mockResolvedValue(new ArrayBuffer(8));
  [play, pause].forEach((f) => f.mockReset());
  play.mockResolvedValue(undefined);
  vi.spyOn(HTMLMediaElement.prototype, "play").mockImplementation(play);
  vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(pause);
  URL.createObjectURL = vi.fn(() => "blob:made");
  URL.revokeObjectURL = vi.fn();
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
  localStorage.clear();
  vi.restoreAllMocks();
});

describe("the sound that was recorded", () => {
  it("offers only what the recording has", () => {
    expect(show(true, false)).toContain("Microphone");
    expect(show(true, false)).not.toContain("Computer");
    expect(show(false, true)).not.toContain("Microphone");
  });

  it("is not there at all without a recorded sound, and what is to be said comes first", () => {
    const text = show(false, false);
    expect(text).not.toContain("Recorded");
    expect(text).not.toContain("Voice timing");
    expect(at.querySelector("h3, h4")?.textContent).toContain("Say this");
  });

  it("shows the voice timing without a click, because the page has the room", () => {
    expect(show(true, true)).toContain("Voice timing");
  });
});

describe("the sounds to add", () => {
  it("are all on one page, music and effects", () => {
    show(false, false);
    const cards = at.querySelectorAll(".e-sound");
    expect(cards.length).toBe(SOUNDS.length + STYLES.length);
  });

  it("play when pressed and stop when pressed again, never by moving over them", async () => {
    show(false, false);
    const card = button("Listen to Whoosh");
    act(() => void card.dispatchEvent(new MouseEvent("mouseover", { bubbles: true })));
    act(() => void card.dispatchEvent(new PointerEvent("pointerover", { bubbles: true })));
    expect(trySound).not.toHaveBeenCalled();
    await press("Listen to Whoosh");
    expect(trySound).toHaveBeenCalledWith({ kind: "whoosh", style: undefined });
    expect(play).toHaveBeenCalledTimes(1);
    pause.mockClear();
    await press("Stop Whoosh");
    expect(pause).toHaveBeenCalled();
    expect(button("Listen to Whoosh")).toBeTruthy();
    await press("Listen to Whoosh");
    expect(trySound).toHaveBeenCalledTimes(1);
  });

  it("are quiet as soon as the film runs", async () => {
    show(false, false);
    await press("Listen to Whoosh");
    show(false, false, true);
    expect(at.querySelector('[aria-pressed="true"]')).toBeNull();
  });

  it("say nothing more when one cannot be made", async () => {
    trySound.mockRejectedValue(new Error("no"));
    show(false, false);
    await press("Listen to Whoosh");
    expect(at.querySelector('[aria-pressed="true"]')).toBeNull();
  });

  it("are added with the plus", async () => {
    show(false, false);
    await press("Add Whoosh");
    expect(ops[0]).toMatchObject({ op: "add_sound", kind: "whoosh", start_ms: 0 });
  });
});
