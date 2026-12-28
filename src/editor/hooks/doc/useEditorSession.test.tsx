// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { DOC } from "../../shell/shellFixture";

vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock("./usePreviewBg", () => ({ usePreviewBg: () => null }));
vi.mock("./useCursorData", () => ({ useCursorData: () => ({}) }));

const RECORDING: EditDoc = {
  ...DOC,
  settings: { ...DOC.settings, audio_offset_ms: 0, audio_mic_volume: 1, audio_sys_volume: 1 },
};
const UNREAD = "The edits of this recording cannot be read right now: Access is denied.";
let disk: EditDoc;
let blocked = false;
let joined: Promise<void> = Promise.resolve();
const calls: string[] = [];
const said = (what: string) => calls.filter((c) => c === what).length;

const read = () => {
  calls.push("read");
  return blocked ? Promise.reject(UNREAD) : Promise.resolve(disk);
};
vi.mock("../../../shared/ipc", () => {
  const nothing = () => Promise.resolve([]);
  return {
    DEFAULT_PROXY_HEIGHT: 720,
    getEdit: () => read(),
    editLost: async () => false,
    applyEditOp: async (_: string, op: EditOp) => {
      calls.push(op.op);
      if (blocked) throw UNREAD;
      disk = { ...disk, trim: { in_ms: 5, out_ms: 9 } };
      return disk;
    },
    saveEdit: async (_: string, doc: EditDoc) => {
      await new Promise((r) => setTimeout(r, 10));
      if (blocked) throw UNREAD;
      calls.push("save");
      disk = doc;
    },
    ensurePreviewAudio: async () => {
      calls.push("mix");
      const s = disk.settings;
      return `mix_${s.audio_offset_ms}_${s.audio_mic_volume}_${s.audio_sys_volume}.m4a`;
    },
    audioPeaks: async (_: string, which: string) => {
      calls.push(`peaks ${which}`);
      return { per_sec: 1, peaks: [disk.settings.audio_offset_ms] };
    },
    fileSrc: (p: string) => p,
    setCapturable: nothing,
    cameraTrack: nothing,
    previewLayout: nothing,
    previewLayouts: nothing,
    clickTrack: nothing,
    ensureThumbs: nothing,
    detectSilences: nothing,
    ensureProxy: nothing,
    getProjectManifest: () => Promise.resolve({ preprocessed: true }),
    cancelExport: nothing,
    joinSegments: () => {
      calls.push("join");
      return joined;
    },
  };
});

import { useEditorSession } from "./useEditorSession";

let s: ReturnType<typeof useEditorSession>;
let root: Root;
const Harness = () => {
  s = useEditorSession("C:/rec", 720, 10_000);
  return null;
};
const wait = async (ms = 0) => {
  for (let i = 0; i < 4; i++) await act(() => vi.advanceTimersByTimeAsync(ms / 4));
};
const open = async () => {
  root = createRoot(document.createElement("div"));
  act(() => root.render(<Harness />));
  await wait();
};
const save = (part: Partial<EditDoc["settings"]>) =>
  void s.saveDocSettings({ ...s.docRef.current!.settings, ...part });

beforeEach(() => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.useFakeTimers();
  disk = RECORDING;
  blocked = false;
  joined = Promise.resolve();
  calls.length = 0;
});
afterEach(() => {
  act(() => root.unmount());
  vi.useRealTimers();
});

describe("a recording whose edits cannot be read", () => {
  it("says so instead of opening forever, and opens on another try", async () => {
    blocked = true;
    await open();
    expect(s.doc).toBeNull();
    expect(s.notice).toMatchObject({ title: "Your edits did not open", text: UNREAD });
    blocked = false;
    act(() => s.notice!.onRetry());
    await wait();
    expect([s.doc, s.notice]).toEqual([RECORDING, null]);
  });

  it("says that a change was not saved, and makes the same change on another try", async () => {
    await open();
    blocked = true;
    const op: EditOp = { op: "split_at", at_ms: 4000 };
    await act(async () => expect(await s.applyOp(op)).toBeNull());
    expect(s.notice).toMatchObject({ title: "That change was not saved", text: UNREAD });
    expect([s.doc, s.canUndo]).toEqual([RECORDING, false]);
    blocked = false;
    await act(async () => s.notice!.onRetry());
    expect(said("split_at")).toBe(2);
    expect([s.doc!.trim, s.canUndo, s.notice]).toEqual([{ in_ms: 5, out_ms: 9 }, true, null]);
  });

  it("says that a setting was not saved, and saves what is on screen on another try", async () => {
    await open();
    blocked = true;
    save({ audio_mic_volume: 0.5 });
    await wait(100);
    expect(s.notice).toMatchObject({ title: "That change was not saved", text: UNREAD });
    expect(s.doc!.settings.audio_mic_volume).toBe(0.5);
    blocked = false;
    act(() => s.notice!.onRetry());
    await wait(100);
    expect([disk.settings.audio_mic_volume, s.notice]).toEqual([0.5, null]);
  });

  it("says so when an undo could not be saved", async () => {
    await open();
    await act(async () => void (await s.applyOp({ op: "split_at", at_ms: 4000 })));
    blocked = true;
    act(() => void s.undo());
    await wait(100);
    expect(s.notice).toMatchObject({ title: "That change was not saved", text: UNREAD });
    blocked = false;
    act(() => s.notice!.onRetry());
    await wait(100);
    expect([disk.trim, s.notice]).toEqual([RECORDING.trim, null]);
  });

  it("keeps the undo steps as they are when a reload fails", async () => {
    await open();
    blocked = true;
    await act(async () => s.reloadDoc());
    expect(s.notice).toMatchObject({ text: UNREAD });
    expect(s.canUndo).toBe(false);
  });
});

describe("the sound the preview plays", () => {
  it("is asked for once when a recording opens", async () => {
    await open();
    await wait(1000);
    expect([said("mix"), said("peaks mic"), said("peaks system")]).toEqual([1, 1, 1]);
    expect(s.audioUrl).toBe("mix_0_1_1.m4a");
  });

  it("is mixed again once a volume is saved, and the waveforms stay", async () => {
    await open();
    save({ audio_mic_volume: 0.5 });
    await wait(1000);
    expect(calls.lastIndexOf("mix")).toBeGreaterThan(calls.indexOf("save"));
    expect(s.audioUrl).toBe("mix_0_0.5_1.m4a");
    expect(said("peaks mic")).toBe(1);
  });

  it("follows the last of two saves in a row, and the waveforms follow the offset", async () => {
    await open();
    save({ audio_offset_ms: 40 });
    save({ audio_offset_ms: 80 });
    await wait(1000);
    expect(s.audioUrl).toBe("mix_80_1_1.m4a");
    expect(s.sound.mic?.peaks).toEqual([80]);
  });

  it("is left alone by a change that has nothing to do with it", async () => {
    await open();
    await act(async () => void (await s.applyOp({ op: "split_at", at_ms: 4000 })));
    await wait(1000);
    expect([said("mix"), said("peaks mic")]).toEqual([1, 1]);
  });
});

describe("a recording whose camera or microphone was switched during the take", () => {
  it("loads the camera and the sound only after their pieces are joined", async () => {
    let done = () => {};
    joined = new Promise((r) => (done = r));
    await open();
    expect([s.webcamSrc, said("mix"), said("peaks mic")]).toEqual(["", 0, 0]);
    done();
    await wait();
    expect([s.webcamSrc, said("mix"), said("peaks mic")]).toEqual(["C:/rec\\webcam.webm", 1, 1]);
  });

  it("still opens when the pieces cannot be joined", async () => {
    joined = Promise.reject(new Error("no disk space"));
    await open();
    expect(s.webcamSrc).toBe("C:/rec\\webcam.webm");
  });
});
