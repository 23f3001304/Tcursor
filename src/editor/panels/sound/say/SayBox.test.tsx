// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../../shared/edit";
import { said } from "../../../../shared/sound/sound.fixture";
import type { Say } from "../../../../shared/sound/types";
import { complain, write } from "../../../hooks/make/saying";
import { DOC, editsFor, shellProps } from "../../../shell/shellFixture";
import { SayBox } from "./SayBox";

const { voiceList, voiceSay } = vi.hoisted(() => ({ voiceList: vi.fn(), voiceSay: vi.fn() }));
vi.mock("../../../../shared/ipc/voice", () => ({
  voiceList,
  voiceSay,
  voiceStop: vi.fn(),
  onVoiceNow: async () => () => {},
}));

const WHO = {
  by: "Windows",
  voices: [
    { name: "Ada", about: "Woman", language: "en-US", told: false },
    { name: "Otto", about: "Man", language: "de-DE", told: false },
  ],
  usual: "Ada",
  told: false,
};
const trials = { now: null, press: vi.fn(), stop: vi.fn() };
const openVoices = vi.fn();
let root: Root, at: HTMLDivElement;
let ops: EditOp[];

async function show(room = true) {
  let doc: EditDoc = { ...DOC, trim: { in_ms: 0, out_ms: 0 } };
  const apply = async (op: EditOp) => {
    ops.push(op);
    const all = op.op === "batch" ? op.ops : [op];
    const made = all.map((o, i) => ({ ...o, id: `snd${i}`, layer: 0 })) as unknown as EditDoc["sounds"];
    return room ? (doc = { ...doc, sounds: made }) : doc;
  };
  const edits = editsFor(doc, { apply, doc: () => doc });
  const p = shellProps({ doc, edits, openVoices, timeMsRef: { current: 1000 } });
  await act(async () => root.render(<SayBox p={p} trials={trials} />));
}
const button = (name: string) =>
  [...at.querySelectorAll("button")].find((b) => (b.ariaLabel ?? b.textContent) === name)!;
const press = (name: string) => act(async () => button(name).click());
const typed = (say: string) => act(async () => write({ say }));

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  at = document.body.appendChild(document.createElement("div"));
  root = createRoot(at);
  ops = [];
  write({ say: "", voice: undefined, how: undefined, pace: undefined });
  voiceList.mockReset().mockResolvedValue(WHO);
  voiceSay.mockReset().mockImplementation(async (_: string, of: Say) => said(of.say));
  [trials.press, trials.stop, openVoices].forEach((f) => f.mockClear());
});
afterEach(() => {
  act(() => root.unmount());
  at.remove();
});

it("shows who can speak, the usual one picked, and lets you listen first", async () => {
  await show();
  const rows = [...at.querySelectorAll('[role="radio"]')];
  expect(rows.map((r) => [r.textContent, r.getAttribute("aria-checked")])).toEqual([
    ["AdaWoman, English US", "true"],
    ["OttoMan, German DE", "false"],
  ]);
  await press("Listen to Otto");
  expect(trials.press).toHaveBeenCalledWith("voice-Otto", { voice: "Otto" });
  expect(voiceSay).not.toHaveBeenCalled();
});

it("says each paragraph and lays a block for each at the playhead", async () => {
  await show();
  expect(button("Say it at the playhead").disabled).toBe(true);
  await typed("One two.\n\nThree.");
  await act(async () => (at.querySelectorAll('[role="radio"]')[1] as HTMLElement).click());
  await press("Say it at the playhead");
  expect(voiceSay.mock.calls.map((c) => [c[0], c[1].say, c[1].voice])).toEqual([
    ["C:/p", "One two.", "Otto"],
    ["C:/p", "Three.", "Otto"],
  ]);
  const all = ops[0].op === "batch" ? ops[0].ops : [];
  expect(all.map((o) => o.op === "add_sound" && [o.kind, o.start_ms])).toEqual([
    ["speech", 1000],
    ["speech", 2500],
  ]);
  expect(at.querySelector("textarea")!.value).toBe("");
});

it("says what is wrong, and keeps the text", async () => {
  await show();
  voiceSay.mockRejectedValueOnce("The voice is gone.");
  await typed("One.");
  await press("Say it at the playhead");
  expect(at.querySelector('[role="alert"]')!.textContent).toBe("The voice is gone.");
  expect(ops).toEqual([]);
  expect(at.querySelector("textarea")!.value).toBe("One.");
});

it("says so when there is no room", async () => {
  await show(false);
  await typed("One.");
  await press("Say it at the playhead");
  expect(at.textContent).toContain("The video ends before that");
  await act(async () => complain(""));
});

it("tells that better voices than those of Windows exist, and asks how only where it is understood", async () => {
  await show();
  expect(at.querySelector('[aria-label="How it is said"]')).toBeNull();
  await press("See the other voices");
  expect(openVoices).toHaveBeenCalled();
  voiceList.mockResolvedValue({
    ...WHO,
    by: "ElevenLabs",
    voices: WHO.voices.map((v) => ({ ...v, told: true })),
  });
  act(() => root.unmount());
  root = createRoot(at);
  await show();
  expect(at.querySelector('[aria-label="How it is said"]')).toBeTruthy();
  expect(at.textContent).not.toContain("voices of Windows");
});
