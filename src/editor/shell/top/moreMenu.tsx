import {
  IconArrowsMaximize,
  IconDeviceTv,
  IconKeyboard,
  IconVolume,
  IconVolumeOff,
} from "@tabler/icons-react";
import type { MenuSpec } from "../../menu/types";
import { setViewMode, VIEW_MODES, type ViewMode } from "../../stage/transport/viewMode";

const QUALITIES = [
  [480, "Faster"],
  [720, "Normal"],
  [1080, "Sharper"],
] as const;
const LOUD = [25, 50, 75, 100];
const icon = (I: typeof IconVolume) => <I size={17} stroke={1.7} />;

export function moreMenu(p: {
  view: ViewMode;
  quality: number;
  setQuality: (q: number) => void;
  muted: boolean;
  onMute: () => void;
  volume: number;
  setVolume: (v: number) => void;
  openShortcuts: () => void;
}): MenuSpec {
  return {
    title: "More",
    hint: "Find an option",
    items: [
      {
        label: "Picture size",
        icon: icon(IconArrowsMaximize),
        more: VIEW_MODES.find((v) => v.id === p.view)!.label,
        sub: VIEW_MODES.map((v) => ({ label: v.label, on: v.id === p.view, run: () => setViewMode(v.id) })),
      },
      {
        label: "Preview quality",
        icon: icon(IconDeviceTv),
        more: `${p.quality}p`,
        sub: QUALITIES.map(([q, label]) => ({
          label,
          more: `${q}p`,
          on: q === p.quality,
          run: () => p.setQuality(q),
        })),
      },
      {
        label: "Preview volume",
        icon: icon(IconVolume),
        more: `${p.volume}%`,
        sub: LOUD.map((v) => ({
          label: `${v}%`,
          on: v === p.volume && !p.muted,
          run: () => {
            p.setVolume(v);
            if (p.muted) p.onMute();
          },
        })),
      },
      { label: "Mute the preview", icon: icon(IconVolumeOff), on: p.muted, run: p.onMute },
      "-",
      { label: "Keyboard shortcuts", icon: icon(IconKeyboard), keys: "?", run: p.openShortcuts },
    ],
  };
}
