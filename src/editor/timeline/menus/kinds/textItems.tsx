import { IconCursorText, IconPalette, IconTarget, IconTypography, IconWaveSine } from "@tabler/icons-react";
import type { TextAnchor, TextItem } from "../../../../shared/edit";
import { ANIM_OPTIONS, SIZE_OPTIONS } from "../../../inspectors/text/textModel";
import type { MenuItem } from "../../../menu/types";
import type { Picked } from "../../../model/selected";
import { TEXT_STYLE_OPTIONS } from "../../../panels/textStyles";
import type { ShellProps } from "../../../shell/shellProps";
import { choices, icon, type Choice } from "../parts";
import { labelOf, pairs, setter } from "./setter";

const HEIGHTS: Choice<"top" | "mid" | "bottom">[] = [
  ["Top", "top"],
  ["Middle", "mid"],
  ["Bottom", "bottom"],
];

export function textItems(p: ShellProps, text: TextItem, hits: Picked["hits"]): MenuItem[] {
  const set = setter(p, hits);
  const one = hits.length === 1;
  const col = (pos: TextAnchor) => pos.slice(pos.indexOf("_") + 1);
  return [
    ...(one ? [{ label: "Edit the words", icon: icon(IconCursorText), run: () => p.focusWords() }] : []),
    {
      label: "Style",
      icon: icon(IconPalette),
      more: labelOf(TEXT_STYLE_OPTIONS, text.style),
      sub: choices(pairs(TEXT_STYLE_OPTIONS), text.style, (style) =>
        set("text", (h) => ({ op: "update_text", id: h.text.id, style })),
      ),
    },
    {
      label: "Size",
      icon: icon(IconTypography),
      more: labelOf(SIZE_OPTIONS, text.size),
      sub: choices(pairs(SIZE_OPTIONS), text.size, (size) =>
        set("text", (h) => ({ op: "update_text", id: h.text.id, size })),
      ),
    },
    {
      label: "Appears with",
      icon: icon(IconWaveSine),
      more: labelOf(ANIM_OPTIONS, text.anim_in),
      sub: choices(pairs(ANIM_OPTIONS), text.anim_in, (anim_in) =>
        set("text", (h) => ({ op: "update_text", id: h.text.id, anim_in })),
      ),
    },
    {
      label: "Place",
      icon: icon(IconTarget),
      sub: HEIGHTS.map(([label, row]) => ({
        label,
        on: text.pos.startsWith(row),
        run: () =>
          set("text", ({ text: t }) => ({
            op: "update_text",
            id: t.id,
            pos: `${row}_${col(t.pos)}` as TextAnchor,
            offset: [0, 0],
          })),
      })),
    },
  ];
}
