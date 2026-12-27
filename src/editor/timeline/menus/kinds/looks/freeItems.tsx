import {
  IconCursorText,
  IconPalette,
  IconSparkles,
  IconPlayerSkipForward,
  IconWaveSine,
} from "@tabler/icons-react";
import type { Look } from "../../../../../shared/edit";
import { MOTIONS, STYLES } from "../../../../../shared/words/recipes";
import type { WordsChange } from "../../../../../shared/words/types";
import { FREE_TEXT, whole } from "../../../../../shared/words/words";
import { tidy, type MenuItem } from "../../../../menu/types";
import type { Picked } from "../../../../model/selected";
import type { ShellProps } from "../../../../shell/shellProps";
import { READY_THINGS } from "../../../model/lookThings";
import type { Thing } from "../../../model/things";
import { choices, icon, type Choice } from "../../parts";
import { setter } from "../setter";

const named = (all: readonly { key: string; name: string }[]): Choice<string>[] =>
  all.map((r) => [r.name, r.key] as const);
const nameOf = (all: readonly { key: string; name: string }[], key: string) =>
  all.find((r) => r.key === key)?.name;

const EFFECTS: Choice<Thing | null>[] = [
  ["None", null],
  ...READY_THINGS.filter((t) => t.look === FREE_TEXT).map((t) => [t.name, t] as const),
];

export function freeItems(p: ShellProps, look: Look, hits: Picked["hits"]): MenuItem[] {
  const { style, motion } = whole(look.words);
  const set = (words: WordsChange) =>
    setter(p, hits)("look", (h) => ({ op: "update_look", id: h.look.id, words }));
  const ids = hits.flatMap((h) => (h.kind === "look" ? h.look.id : []));
  const now = EFFECTS.find(([, t]) => t?.made!.id === look.made?.like)?.[1];
  const one = hits.length === 1;
  return tidy([
    one && { label: "Edit the words", icon: icon(IconCursorText), run: () => p.focusWords() },
    {
      label: "Style",
      icon: icon(IconPalette),
      more: nameOf(STYLES, style),
      sub: choices(named(STYLES), style, (key) => set({ style: key })),
    },
    {
      label: "Motion",
      icon: icon(IconWaveSine),
      more: nameOf(MOTIONS, motion),
      sub: choices(named(MOTIONS), motion, (key) => set({ motion: key })),
    },
    {
      label: "Effect",
      icon: icon(IconSparkles),
      more: look.made?.name,
      sub: choices(EFFECTS, now, (t) => {
        if (t) return void p.edits.looks.swapMade(ids, t);
        setter(p, hits)("look", (h) => ({ op: "update_look", id: h.look.id, made: null }));
      }),
    },
    one && {
      label: "Whole video",
      icon: icon(IconPlayerSkipForward),
      on: look.whole,
      run: () => void p.edits.looks.setWhole(look.id, !look.whole),
    },
  ]);
}
