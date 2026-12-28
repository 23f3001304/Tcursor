import { IconAdjustments, IconArrowMerge, IconCursorText, IconGauge, IconLayout } from "@tabler/icons-react";
import { LAYOUT_PRESETS, layoutOps, type LayoutChoice } from "../../inspectors/layout/layoutModel";
import type { MenuItem } from "../../menu/types";
import type { Picked } from "../../model/selected";
import { hides, strengthOf, strengthShare } from "../../model/strength";
import type { ShellProps } from "../../shell/shellProps";
import { amountOf } from "../quick/mainValue";
import { captionItems } from "./captionItems";
import { lookItems } from "./kinds/looks/lookItems";
import { soundItems } from "./kinds/soundItems";
import { labelOf, pairs, setter } from "./kinds/setter";
import { textItems } from "./kinds/textItems";
import { zoomItems } from "./kinds/zoomItems";
import { choices, icon, nearest, type Choice } from "./parts";
import { swapMask } from "./swapMask";

export const SPEEDS: Choice<number>[] = [
  ["Slow motion", 0.5, "0.5×"],
  ["Faster", 1.5, "1.5×"],
  ["Double", 2, "2×"],
  ["Very fast", 4, "4×"],
  ["Blink", 8, "8×"],
];
const POWERS: Choice<number>[] = [
  ["Light", 30, "30%"],
  ["Medium", 55, "55%"],
  ["Strong", 85, "85%"],
];

export function kindItems(p: ShellProps, { first, hits }: Picked): MenuItem[] {
  const set = setter(p, hits);
  const one = hits.length === 1;

  switch (first.kind) {
    case "zoom":
      return zoomItems(p, first.zoom, hits);
    case "text":
      return textItems(p, first.text, hits);
    case "fx":
    case "mask": {
      const { kind } = first.effect;
      const now = amountOf(first, p.doc.settings.clickfx.spotlight_dim)!;
      const share = hides(kind) ? strengthShare(now) : Math.round(now * 100);
      return [
        {
          label: hides(kind) ? "Strength" : "Darkness",
          icon: icon(IconAdjustments),
          more: `${share}%`,
          sub: choices(POWERS, nearest(POWERS, share, 2), (v) =>
            set(first.kind, (h) => ({
              op: "update_effect",
              id: h.effect.id,
              ...(hides(kind) ? { strength: strengthOf(v) } : { dim: v / 100 }),
            })),
          ),
        },
        ...(hides(kind) && one ? [swapMask(p, first.effect, kind)] : []),
      ];
    }
    case "sound":
    case "voice":
    case "music":
      return soundItems(p, first.sound, hits);
    case "look":
      return lookItems(p, first.look, hits);
    case "layout": {
      const { layout } = first;
      return [
        {
          label: "Arrangement",
          icon: icon(IconLayout),
          more: labelOf(LAYOUT_PRESETS, layout.layout as LayoutChoice),
          sub: choices(pairs(LAYOUT_PRESETS), layout.layout as LayoutChoice, (v) =>
            set("layout", (h) => layoutOps(h.layout.id, v)),
          ),
        },
      ];
    }
    case "speed":
      return [
        {
          label: "Speed",
          icon: icon(IconGauge),
          more: `${+first.speed.factor.toFixed(2)}×`,
          sub: choices(SPEEDS, nearest(SPEEDS, first.speed.factor), (factor) =>
            set("speed", (h) => ({ op: "update_speed", id: h.speed.id, factor })),
          ),
        },
      ];
    case "caption":
      return [
        ...(one
          ? [
              { label: "Edit the words", icon: icon(IconCursorText), run: () => p.focusWords() },
              {
                label: "Join with the next one",
                icon: icon(IconArrowMerge),
                off: p.doc.captions[p.doc.captions.length - 1]?.id === first.caption.id,
                run: () => void p.edits.run({ op: "merge_captions", id: first.caption.id }),
              },
            ]
          : []),
        ...captionItems(p),
      ];
    default:
      return [];
  }
}
