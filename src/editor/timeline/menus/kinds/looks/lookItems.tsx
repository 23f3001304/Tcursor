import {
  IconAdjustments,
  IconArrowsExchange,
  IconCursorText,
  IconPlayerSkipForward,
  IconRestore,
} from "@tabler/icons-react";
import type { Look } from "../../../../../shared/edit";
import { entryOf } from "../../../../../shared/looks/catalog";
import { hasStrength, isChanged } from "../../../../../shared/looks/look";
import { isMade } from "../../../../../shared/made/made";
import { readyFor } from "../../../../../shared/made/recipes";
import { swapsFor } from "../../../../inspectors/look/LookInspector";
import { tidy, type MenuItem } from "../../../../menu/types";
import { isFree } from "../../../../model/freeText";
import { isGraphic } from "../../../../model/graphic";
import type { Picked } from "../../../../model/selected";
import type { ShellProps } from "../../../../shell/shellProps";
import { lookThing, readyThing, wantsWords } from "../../../model/lookThings";
import { choices, icon, nearest, type Choice } from "../../parts";
import { setter } from "../setter";
import { freeItems } from "./freeItems";
import { graphicItems } from "./graphicItems";

const STRENGTHS: Choice<number>[] = [
  ["Light", 0.3, "30%"],
  ["Medium", 0.6, "60%"],
  ["Strong", 0.9, "90%"],
];

export function lookItems(p: ShellProps, look: Look, hits: Picked["hits"]): MenuItem[] {
  if (isFree(look)) return freeItems(p, look, hits);
  if (isGraphic(look)) return graphicItems(p, look, hits);
  const entry = entryOf(look.look);
  if (!entry) return [];
  const ids = hits.flatMap((h) => (h.kind === "look" ? [h.look.id] : []));
  const one = ids.length === 1;
  const { swap, swapMade } = p.edits.looks;
  const swaps = isMade(look.look)
    ? {
        label: "Start from another",
        sub: readyFor(look).map((r) => ({
          label: r.name,
          on: r.key === look.made?.like,
          run: () => void swapMade(ids, readyThing(r)),
        })),
      }
    : {
        label: "Swap for…",
        sub: choices(
          swapsFor(look.look).map((e) => [e.name, e.key] as const),
          look.look,
          (key) => void swap(ids, key),
        ),
      };
  return tidy([
    one &&
      wantsWords(lookThing(entry)) && {
        label: "Edit the words",
        icon: icon(IconCursorText),
        run: () => p.focusWords(),
      },
    { ...swaps, icon: icon(IconArrowsExchange) },
    hasStrength(look) && {
      label: "Strength",
      icon: icon(IconAdjustments),
      more: `${Math.round(look.strength * 100)}%`,
      sub: choices(STRENGTHS, nearest(STRENGTHS, look.strength), (strength) =>
        setter(p, hits)("look", (h) => ({ op: "update_look", id: h.look.id, strength })),
      ),
    },
    one &&
      entry.place !== "cut" && {
        label: "Whole video",
        icon: icon(IconPlayerSkipForward),
        on: look.whole,
        run: () => void p.edits.looks.setWhole(look.id, !look.whole),
      },
    {
      label: "Reset",
      icon: icon(IconRestore),
      off: hits.every((h) => h.kind === "look" && !isChanged(h.look)),
      run: () => void p.edits.looks.reset(ids),
    },
  ]);
}
