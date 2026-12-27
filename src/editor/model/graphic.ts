import { GRAPHIC, graphicOf, STYLES } from "../../shared/art/ready";
import type { Look } from "../../shared/edit";
import type { Art } from "../../shared/art/types";
import { isFree } from "./freeText";
import type { Thing } from "../timeline/model/things";

export type Graphic = Look & { art: Art };

export const isGraphic = (k: Look | null | undefined): k is Graphic => k?.look === GRAPHIC && !!k.art;

// What stands on the picture as a whole gets larger, while an effect gets stronger.
export const hasSize = (k: Look): boolean => isFree(k) || isGraphic(k);

const KEY = "tcursor.graphics.style";

export function readStyle(): string {
  try {
    const kept = localStorage.getItem(KEY);
    return STYLES.find((s) => s.key === kept)?.key ?? STYLES[0].key;
  } catch {
    return STYLES[0].key;
  }
}

export function writeStyle(key: string): void {
  try {
    localStorage.setItem(KEY, key);
  } catch {}
}

// A ready-made one is added in the style that was chosen last. An asset keeps its own.
export const dressed = (t: Thing): Thing =>
  t.art && !t.art.style && graphicOf(t.art.like ?? "") ? { ...t, art: { ...t.art, style: readStyle() } } : t;
