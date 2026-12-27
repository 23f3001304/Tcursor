import {
  IconArrowsExchange,
  IconCursorText,
  IconPalette,
  IconPlayerSkipForward,
  IconRestore,
} from "@tabler/icons-react";
import { GRAPHIC_GROUPS, GRAPHICS, STYLES } from "../../../../../shared/art/ready";
import { ownWords } from "../../../../../shared/art/read/words";
import { styleOf } from "../../../../../shared/art/read/tones";
import { tidy, type MenuItem } from "../../../../menu/types";
import type { Graphic } from "../../../../model/graphic";
import type { Picked } from "../../../../model/selected";
import type { ShellProps } from "../../../../shell/shellProps";
import { choices, icon } from "../../parts";
import { setter } from "../setter";

const groupOf = (key: string) => GRAPHIC_GROUPS.find((g) => g.key === key)?.name;

export function graphicItems(p: ShellProps, look: Graphic, hits: Picked["hits"]): MenuItem[] {
  const { art } = look;
  const { setWhole, swapGraphic, reset } = p.edits.looks;
  const ids = hits.flatMap((h) => (h.kind === "look" ? h.look.id : []));
  const one = hits.length === 1;
  const style = styleOf(art.style);
  return tidy([
    one &&
      ownWords(art).length > 0 && {
        label: "Edit the words",
        icon: icon(IconCursorText),
        run: () => p.focusWords(),
      },
    {
      label: "Style",
      icon: icon(IconPalette),
      more: style.name,
      sub: choices(
        STYLES.map((s) => [s.name, s.key] as const),
        style.key,
        (key) => setter(p, hits)("look", (h) => ({ op: "update_look", id: h.look.id, art: { style: key } })),
      ),
    },
    {
      label: "Swap for…",
      icon: icon(IconArrowsExchange),
      sub: choices(
        GRAPHICS.map((g) => [g.name, g.key, groupOf(g.group)] as const),
        art.like,
        (key) => void swapGraphic(ids, key),
      ),
    },
    one && {
      label: "Whole video",
      icon: icon(IconPlayerSkipForward),
      on: look.whole,
      run: () => void setWhole(look.id, !look.whole),
    },
    { label: "Reset", icon: icon(IconRestore), run: () => void reset(ids) },
  ]);
}
