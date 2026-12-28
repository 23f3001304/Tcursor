import { describe, expect, it } from "vitest";
import type { WhisperModelDto } from "../../../shared/ipc";
import { doing, firstTimeNote, modelLabel } from "./modelCopy";

const dto = (over: Partial<WhisperModelDto> = {}): WhisperModelDto => ({
  id: "base.en",
  label: "Base (English)",
  bytes: 147_964_211,
  installed: false,
  multilingual: false,
  pack: "captions-base-en",
  ...over,
});

describe("what the captions page says about its model", () => {
  it("names the download before it happens, and never again after", () => {
    expect(firstTimeNote(dto())).toBe("The first time, it downloads 141 MB.");
    expect(firstTimeNote(dto({ installed: true }))).toBeNull();
    expect(firstTimeNote(undefined)).toBeNull();
    expect(modelLabel(dto())).toBe("Base (English), 141 MB to download");
    expect(modelLabel(dto({ installed: true }))).toBe("Base (English)");
  });

  it("says what it is doing while it works", () => {
    expect(doing("idle")).toBeNull();
    expect(doing("downloading")).toBe("Downloading");
    expect(doing("transcribing")).toBe("Listening");
  });
});
