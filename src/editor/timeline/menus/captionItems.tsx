import { IconPalette } from "@tabler/icons-react";
import type { MenuItem } from "../../menu/types";
import { LOOK_PARTS, lookOf, type CaptionLook } from "../../panels/captions/captionLook";
import type { ShellProps } from "../../shell/shellProps";
import { choices, icon, type Choice } from "./parts";

const LOOKS: Choice<CaptionLook>[] = [
  ["Box", "box"],
  ["Plain", "plain"],
  ["Word by word", "word"],
];

export function captionItems(p: ShellProps): MenuItem[] {
  const { settings } = p.doc;
  const now = lookOf(settings.captions);
  return [
    {
      label: "Look of all captions",
      icon: icon(IconPalette),
      more: LOOKS.find(([, v]) => v === now)![0],
      sub: choices(LOOKS, now, (v) =>
        p.saveDocSettings({ ...settings, captions: { ...settings.captions, ...LOOK_PARTS[v] } }),
      ),
    },
  ];
}
