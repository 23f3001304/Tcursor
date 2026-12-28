// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { said, voice } from "../../../shared/sound/sound.fixture";
import type { Say, SoundItem } from "../../../shared/sound/types";
import { pickedOf } from "../../model/selected";
import { ItemPanel } from "../../shell/item/ItemPanel";
import { DOC, NO_PICKS, shellProps } from "../../shell/shellFixture";

const { voiceList, voiceSay } = vi.hoisted(() => ({ voiceList: vi.fn(), voiceSay: vi.fn() }));
vi.mock("../../../shared/ipc/voice", () => ({
  voiceList,
  voiceSay,
  voiceStop: vi.fn(),
  onVoiceNow: async () => () => {},
}));

let root: Root, at: HTMLDivElement;
const applyOp = vi.fn(async () => null);

async function show(sounds: SoundItem[]) {
  const doc: EditDoc = { ...DOC, sounds };
  const ids = sounds.map((s) => s.id);
  const picks = { ...NO_PICKS, picks: ids, picked: pickedOf(doc, ids), onItem: true };
  await act(async () =>
    root.render(<ItemPanel atOnce p={shellProps({ doc, picks, applyOp, dur: 20_000 })} />),
  );
}
const button = (name: string) =>
  [...at.querySelectorAll("button")].find((b) => b.textContent === name || b.ariaLabel === name)!;
const press = (name: string) => act(async () => button(name).click());
const type = (text: string) =>
  act(async () => {
    const box = at.querySelector("textarea")!;
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(box, text);
    box.dispatchEvent(new Event("input", { bubbles: true }));
  });

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  applyOp.mockClear();
  voiceList.mockReset().mockResolvedValue({ by: "Windows", voices: [], usual: "Ada", told: false });
  voiceSay.mockReset().mockImplementation(async (_: string, of: Say) => said(of.say));
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("says the block again with other words, as one piece, and with the voice it had", async () => {
  await show([voice("a", 1000, said("one two", { pace: 0.9 }))]);
  expect(at.querySelector("h2")!.textContent).toBe("Voice");
  expect(button("Say it again").disabled).toBe(true);
  await type("one\nthree");
  await press("Say it again");
  expect(voiceSay).toHaveBeenCalledWith("C:/p", {
    say: "one three",
    voice: "Ada",
    how: undefined,
    pace: 0.9,
    language: undefined,
  });
  expect(applyOp).toHaveBeenCalledWith({ op: "update_sound", id: "a", speech: said("one three") });
  expect(button("Say it again").disabled).toBe(true);
});

it("has the volume of all that are picked, but only one can be said again", async () => {
  await show([voice("a", 1000, said("one")), voice("b", 3000, said("two"))]);
  expect(at.querySelector("textarea")).toBeNull();
  await press("Muted");
  expect(applyOp).toHaveBeenCalledTimes(1);
  expect(JSON.stringify(applyOp.mock.lastCall)).toContain('"id":"b"');
});

it("makes captions from what is said", async () => {
  await show([voice("a", 1000, said("one"))]);
  await press("Captions from what is said");
  expect(applyOp).toHaveBeenCalledWith({ op: "caption_speech" });
});
