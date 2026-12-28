import type { Section } from "../../shell/side/sections";

export interface Setting {
  name: string;
  section: Section;
  words: string;
  deep?: boolean;
}

const set = (section: Section, name: string, words = "", deep = false): Setting => ({
  name,
  section,
  words,
  deep,
});

export const SETTINGS: readonly Setting[] = [
  set("background", "Wallpaper", "picture image background"),
  set("background", "Frame", "window border space margin"),
  set("background", "Padding", "space margin", true),
  set("background", "Corners", "round radius", true),
  set("background", "Blur", "soft background", true),
  set("background", "Brightness", "lighter darker dim video background"),
  set("effects", "Colour look", "grade filter noir vintage"),
  set("effects", "Brightness", "lighter darker", true),
  set("effects", "Contrast", "", true),
  set("effects", "Dark edges", "vignette", true),
  set("effects", "Spotlight all the time", "focus dim cursor always"),
  set("layout", "Layout", "presenter side by side webcam arrange"),
  set("layout", "Screen size", "bigger smaller"),
  set("layout", "Camera size", "bigger smaller webcam"),
  set("cursor", "Cursor look", "mouse pointer style"),
  set("cursor", "Size", "bigger mouse pointer"),
  set("cursor", "When you click", "ripple ring animation"),
  set("cursor", "Show the keys I press", "keyboard shortcuts hotkeys", true),
  set("cursor", "Click bounce", "", true),
  set("camera", "Size", "bigger webcam"),
  set("camera", "Corner", "webcam place position"),
  set("camera", "Move it by hand", "webcam drag"),
  set("camera", "Ring", "webcam border"),
  set("camera", "Shrink while zoomed", "webcam smaller", true),
  set("captions", "Look", "subtitles style"),
  set("captions", "Text size", "subtitles bigger font", true),
  set("captions", "Position", "subtitles top bottom", true),
  set("sound", "Music", "song beat background add"),
  set("sound", "Microphone", "volume loud voice audio mute"),
  set("sound", "Computer", "volume loud system audio mute"),
  set("sound", "Voice timing", "sync delay offset late", true),
];

const NEEDS_CAMERA = new Set(["layoutLayout", "layoutCamera size"]);

export function findSettings(query: string, hasWebcam: boolean): Setting[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return [];
  const score = (s: Setting) => {
    const name = s.name.toLowerCase();
    if (!words.every((w) => `${name} ${s.section} ${s.words}`.includes(w))) return 0;
    return words.every((w) => name.includes(w)) ? 2 : 1;
  };
  return SETTINGS.filter(
    (s) => (hasWebcam || (!NEEDS_CAMERA.has(s.section + s.name) && s.section !== "camera")) && score(s),
  ).sort((a, b) => score(b) - score(a));
}
