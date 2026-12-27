import { invoke } from "@tauri-apps/api/core";
import type { Made, MadeChange } from "../made/types";
import type { Words, WordsChange } from "../words/types";

export interface LookStill {
  look: string;
  jpeg: string;
}

export const lookStills = (folder: string, atMs: number, looks: readonly string[], width: number) =>
  invoke<LookStill[]>("look_stills", { folder, atMs: Math.round(atMs), looks, width });

// Left, top, right and bottom, in parts of the page, or of the window for a text that lies on it.
export type Area = [left: number, top: number, right: number, bottom: number];

export const freeTextArea = (words: Words, page: [number, number], window: [number, number]) =>
  invoke<Area>("free_text_area", { words, page, window });

export const freeTextTry = (words: Words, change: WordsChange) =>
  invoke<Words>("free_text_try", { words, change });

export const madeTry = (made: Made, change: MadeChange) => invoke<Made>("made_try", { made, change });
