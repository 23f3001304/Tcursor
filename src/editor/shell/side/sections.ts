import type { Mark } from "../glyphs/Glyph";

export type Section =
  "background" | "effects" | "graphics" | "cursor" | "camera" | "layout" | "captions" | "sound";

export const SECTIONS: { id: Section; label: string; mark: Mark }[] = [
  { id: "background", label: "Background", mark: "background" },
  { id: "effects", label: "Effects", mark: "effects" },
  { id: "graphics", label: "Graphics", mark: "graphics" },
  { id: "layout", label: "Layout", mark: "layout" },
  { id: "camera", label: "Camera", mark: "camera" },
  { id: "cursor", label: "Cursor", mark: "cursor" },
  { id: "captions", label: "Captions", mark: "captions" },
  { id: "sound", label: "Sound", mark: "sound" },
];

export const sectionsFor = (hasWebcam: boolean) => SECTIONS.filter((s) => s.id !== "camera" || hasWebcam);

export const shownSection = (id: Section, hasWebcam: boolean): Section =>
  id === "camera" && !hasWebcam ? "background" : id;

const KEY = "tcursor.editor.section";

export function readSection(): Section {
  try {
    const v = localStorage.getItem(KEY);
    return SECTIONS.find((s) => s.id === v)?.id ?? "background";
  } catch {
    return "background";
  }
}

export function writeSection(id: Section): void {
  try {
    localStorage.setItem(KEY, id);
  } catch {}
}
