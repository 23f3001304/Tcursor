// @vitest-environment jsdom
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { act } from "react";
import type { ModelLine, ModelState } from "../../../shared/ipc/models";
import { createRoot, type Root } from "react-dom/client";

const emitters: Record<string, (payload: unknown) => void> = {};
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, cb: (e: { payload: unknown }) => void) => {
    emitters[name] = (payload) => cb({ payload });
    return Promise.resolve(() => {
      delete emitters[name];
    });
  },
}));
const MODEL = {
  id: "base.en",
  label: "Base (English)",
  bytes: 1,
  installed: true,
  multilingual: false,
  pack: "captions-base-en" as const,
};
const transcribeProject = vi.fn((_folder: string) => Promise.resolve());
const ipc = vi.hoisted(() => ({ modelsAll: vi.fn(), modelsFetch: vi.fn() }));
const whisperModels = vi.fn(() => Promise.resolve([MODEL]));
vi.mock("../../../shared/ipc", () => ({
  whisperModels: () => whisperModels(),
  transcribeProject: (folder: string) => transcribeProject(folder),
}));

vi.mock("../../../shared/ipc/models", () => ({
  ...ipc,
  onModels: async (heard: (all: unknown) => void) => void (emitters["models-now"] = heard),
  onModelsFar: async (heard: (far: unknown) => void) => void (emitters["models-far"] = heard),
}));

import { models } from "../models/modelsFixture";
import { useTranscribe } from "./useTranscribe";

let api: ReturnType<typeof useTranscribe>;
let done = 0;
let root: Root;
const coming = (state: ModelState, over: Partial<ModelLine> = {}) =>
  models({ "captions-base-en": { state, ...over } });

function Harness() {
  api = useTranscribe("C:/rec", () => {
    done += 1;
  });
  return null;
}
const emit = (name: string, payload: unknown) =>
  act(() => {
    emitters[name](payload);
  });

beforeEach(async () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  done = 0;
  transcribeProject.mockClear();
  whisperModels.mockReset().mockResolvedValue([MODEL]);
  ipc.modelsAll.mockReset().mockResolvedValue(models());
  ipc.modelsFetch.mockReset().mockImplementation(async () => coming("waiting"));
  root = createRoot(document.createElement("div"));
  await act(async () => {
    root.render(<Harness />);
  });
});
afterEach(() => {
  act(() => {
    root.unmount();
  });
});

describe("useTranscribe", () => {
  it("reads the model table on mount", () => {
    expect(api.models).toEqual([MODEL]);
    expect(api.phase).toBe("idle");
  });

  it("walks idle to decoding to transcribing and back to idle, reporting the percent", () => {
    act(() => {
      api.transcribe();
    });
    expect(transcribeProject).toHaveBeenCalledWith("C:/rec");
    expect(api.phase).toBe("decoding");
    emit("asr-progress", { phase: "decode", pct: 50 });
    expect(api.phase).toBe("decoding");
    expect(api.pct).toBe(50);
    emit("asr-progress", { phase: "transcribe", pct: 20 });
    expect(api.phase).toBe("transcribing");
    emit("asr-done", 7);
    expect(api.phase).toBe("idle");
    expect(api.error).toBeNull();
    expect(done).toBe(1);
  });

  it("surfaces a backend error verbatim and returns to idle so the button works again", () => {
    act(() => {
      api.transcribe();
    });
    emit("asr-error", "This recording has no audio to transcribe.");
    expect(api.phase).toBe("idle");
    expect(api.error).toBe("This recording has no audio to transcribe.");
    expect(done).toBe(0);
  });

  describe("with a model that is not there yet", () => {
    beforeEach(async () => {
      whisperModels.mockResolvedValue([{ ...MODEL, installed: false }]);
      act(() => root.unmount());
      root = createRoot(document.createElement("div"));
      await act(async () => root.render(<Harness />));
      await act(async () => api.write("base.en"));
    });

    it("downloads it first, tells how far that is, and then writes", async () => {
      expect(ipc.modelsFetch).toHaveBeenCalledWith("captions-base-en");
      expect(api.phase).toBe("downloading");
      emit("models-now", coming("fetching"));
      emit("models-far", { key: "captions-base-en", far: 0.13 });
      expect([api.phase, api.pct]).toEqual(["downloading", 13]);
      expect(transcribeProject).not.toHaveBeenCalled();
      emit("models-now", coming("ready"));
      expect(transcribeProject).toHaveBeenCalledWith("C:/rec");
      expect(api.phase).toBe("decoding");
    });

    it("says why it did not come, and writes nothing", () => {
      emit("models-now", coming("failed", { why: "There is no connection." }));
      expect([api.phase, api.error]).toEqual(["idle", "There is no connection."]);
      expect(transcribeProject).not.toHaveBeenCalled();
    });

    it("rests when somebody stopped it on another page", () => {
      emit("models-now", coming("part"));
      expect([api.phase, api.error]).toEqual(["idle", null]);
      expect(transcribeProject).not.toHaveBeenCalled();
    });
  });

  it("clears the previous error when a new run starts", () => {
    act(() => {
      api.transcribe();
    });
    emit("asr-error", "nope");
    expect(api.error).toBe("nope");
    act(() => {
      api.transcribe();
    });
    expect(api.error).toBeNull();
  });
});
