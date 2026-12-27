import type { TextLook } from "../../../../hud/settings/settings";
import type { WholeWords, WordsChange } from "../../../../shared/words/types";
import { nameError, nextId } from "../../../panels/layout/named";

export type Keep = "look" | "motion" | "both";
export const KEEPS: { value: Keep; label: string; title: string }[] = [
  { value: "look", label: "Look", title: "Letters, colours, texture and what is behind" },
  { value: "motion", label: "Motion", title: "How it comes in, stays and leaves" },
  { value: "both", label: "Both", title: "The look and the motion" },
];

const LOOK_PARTS = ["face", "ink", "accent", "back", "behind", "air", "trail", "echo"] as const;
const MOTION_PARTS = ["show", "from", "steps", "waves", "play", "marks", "warp", "finish"] as const;

// Everything of the part is written down, also what is as usual, so it takes the place of whatever the
// text has when it is used. How large the letters are stays with the text.
export function kept(w: WholeWords, keep: Keep): WordsChange {
  const take = (keys: readonly (keyof WholeWords)[]) => Object.fromEntries(keys.map((key) => [key, w[key]]));
  const { size: _size, side: _side, fill: _fill, ...face } = w.face;
  const look = { style: w.style || null, ...take(LOOK_PARTS), face };
  const motion = { motion: w.motion || null, ...take(MOTION_PARTS) };
  return { ...(keep !== "look" && motion), ...(keep !== "motion" && look) } as WordsChange;
}

export const hasLook = (t: TextLook): boolean => !!t.words.ink;
export const hasMotion = (t: TextLook): boolean => !!t.words.steps;
export const saysOf = (t: TextLook): string => {
  if (hasLook(t) && hasMotion(t)) return "Look and motion";
  return hasLook(t) ? "Look" : "Motion";
};

interface WithTexts {
  text_looks?: TextLook[];
}

export function addTextLook<S extends WithTexts>(s: S, name: string, words: WordsChange): S {
  const list = s.text_looks ?? [];
  if (nameError(name, list)) return s;
  return { ...s, text_looks: [...list, { id: nextId("tl", list), name: name.trim(), words }] };
}
export function renameTextLook<S extends WithTexts>(s: S, id: string, name: string): S {
  const list = s.text_looks ?? [];
  if (nameError(name, list, id)) return s;
  return { ...s, text_looks: list.map((t) => (t.id === id ? { ...t, name: name.trim() } : t)) };
}
export const removeTextLook = <S extends WithTexts>(s: S, id: string): S => ({
  ...s,
  text_looks: (s.text_looks ?? []).filter((t) => t.id !== id),
});
