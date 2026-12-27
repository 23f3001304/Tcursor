import groups from "../../../src-tauri/src/edit/words/recipes/groups.json";
import motions from "../../../src-tauri/src/edit/words/recipes/motions.json";
import styles from "../../../src-tauri/src/edit/words/recipes/styles.json";
import texts from "../../../src-tauri/src/edit/words/recipes/texts.json";
import interfaceTexts from "../../../src-tauri/src/edit/words/recipes/texts/interface.json";
import movingTexts from "../../../src-tauri/src/edit/words/recipes/texts/moving.json";
import textures from "../../../src-tauri/src/edit/words/recipes/textures.json";
import type { Hex } from "./tone";
import type { Stuff, WordsChange } from "./types";

export interface Recipe {
  key: string;
  name: string;
  say: string;
  words: WordsChange;
}

export interface TextureRecipe extends Omit<Recipe, "words"> {
  words: { tones?: Hex[]; stuff: Partial<Stuff> };
}

export interface MotionRecipe extends Recipe {
  group: string;
  secs: number;
}

export interface Group {
  key: string;
  name: string;
}

export const MOTION_GROUPS: readonly Group[] = motions.groups;
// What the ready texts stand under: the kinds of movement first, then the others.
export const TEXT_GROUPS: readonly Group[] = [...motions.groups, ...groups];
export const STYLES = styles as unknown as readonly Recipe[];
export const TEXTURES = textures as unknown as readonly TextureRecipe[];
export const MOTIONS = motions.motions as unknown as readonly MotionRecipe[];
export const TEXTS = [texts, interfaceTexts, movingTexts].flat() as unknown as readonly MotionRecipe[];

// The name under which the engine draws a picture of a ready-made part (`look_stills`).
export const textStill = (kind: "text" | "style" | "texture" | "motion", key: string): string =>
  `free-text/${kind}/${key}`;

const USUAL = "rise";
export const textOf = (key: string): MotionRecipe | undefined => TEXTS.find((t) => t.key === key);
export const FIRST_TEXT: MotionRecipe = textOf(USUAL) ?? TEXTS[0];
