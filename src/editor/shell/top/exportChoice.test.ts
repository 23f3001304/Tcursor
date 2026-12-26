// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { DEFAULT_EXPORT_SETTINGS } from "../../../shared/ipc";
import { crfOf, qualityOf, readExportChoice, writeExportChoice } from "./exportChoice";

beforeEach(() => localStorage.clear());

describe("export quality", () => {
  it("reads as a percentage where higher is better, and survives the round trip", () => {
    expect(qualityOf(18)).toBe(100);
    expect(qualityOf(28)).toBe(0);
    for (let crf = 18; crf <= 28; crf++) expect(crfOf(qualityOf(crf))).toBe(crf);
  });
});

describe("the remembered export choice", () => {
  it("starts from the defaults and keeps what was last used", () => {
    expect(readExportChoice()).toEqual(DEFAULT_EXPORT_SETTINGS);
    const mine = { format: "gif", resolution: "p720", fps: "f30", quality_crf: 20 } as const;
    writeExportChoice(mine);
    expect(readExportChoice()).toEqual(mine);
  });

  it("falls back field by field when the stored value is not one the app knows", () => {
    localStorage.setItem(
      "tcursor.editor.export",
      JSON.stringify({ format: "avi", resolution: "p1080", quality_crf: 99 }),
    );
    expect(readExportChoice()).toEqual({ ...DEFAULT_EXPORT_SETTINGS, resolution: "p1080" });
    localStorage.setItem("tcursor.editor.export", "{broken");
    expect(readExportChoice()).toEqual(DEFAULT_EXPORT_SETTINGS);
  });
});
