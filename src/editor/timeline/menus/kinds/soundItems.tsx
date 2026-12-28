import { IconMusic, IconPlayerSkipForward, IconVolume, IconVolumeOff } from "@tabler/icons-react";
import type { SoundItem } from "../../../../shared/edit";
import { isMusic, STYLES } from "../../../../shared/sound/catalog";
import type { MenuItem } from "../../../menu/types";
import type { Picked } from "../../../model/selected";
import type { ShellProps } from "../../../shell/shellProps";
import { oneOp } from "../../model/blockOps";
import { choices, icon, nearest, type Choice } from "../parts";
import { labelOf, pairs } from "./setter";

const VOLUMES: Choice<number>[] = [
  ["Very quiet", 0.25, "25%"],
  ["Quiet", 0.5, "50%"],
  ["As made", 1, "100%"],
  ["Loud", 1.5, "150%"],
];
const STYLE_NAMES = STYLES.map((s) => ({ value: s.key, label: s.name }));

export function soundItems(p: ShellProps, sound: SoundItem, hits: Picked["hits"]): MenuItem[] {
  const ids = hits.flatMap((h) => (h.kind === "sound" || h.kind === "music" ? h.sound.id : []));
  const set = (patch: { gain?: number; muted?: boolean; whole?: boolean; music?: { style: string } }) =>
    void p.edits.run(oneOp(ids.map((id) => ({ op: "update_sound", id, ...patch }))));
  const gain = sound.gain ?? 1;
  const music: MenuItem[] = [
    {
      label: "Style",
      icon: icon(IconMusic),
      more: labelOf(STYLE_NAMES, sound.music?.style ?? null),
      sub: choices(pairs(STYLE_NAMES), sound.music?.style, (style) => set({ music: { style } })),
    },
  ];
  return [
    ...(isMusic(sound) ? music : []),
    {
      label: "Volume",
      icon: icon(IconVolume),
      more: `${Math.round(gain * 100)}%`,
      sub: choices(VOLUMES, nearest(VOLUMES, gain), (v) => set({ gain: v })),
    },
    {
      label: "Mute",
      icon: icon(IconVolumeOff),
      on: !!sound.muted,
      run: () => set({ muted: !sound.muted }),
    },
    ...(isMusic(sound) && !sound.whole && ids.length === 1
      ? [
          {
            label: "Keep on for the whole video",
            icon: icon(IconPlayerSkipForward),
            run: () => set({ whole: true }),
          },
        ]
      : []),
  ];
}
