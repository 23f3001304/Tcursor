import { IconEye, IconEyeOff, IconVolume, IconVolumeOff } from "@tabler/icons-react";
import { tidy, type MenuSpec } from "../../menu/types";
import type { ShellProps } from "../../shell/shellProps";
import type { TrackId } from "../model/blocks";
import { TRACK_NAMES } from "../model/tracks";
import { allOf, icon } from "./parts";
import { canHide, setShown } from "./trackState";

export function headMenu(p: ShellProps, id: TrackId, off: ReadonlySet<TrackId>): MenuSpec {
  const name = TRACK_NAMES[id];
  const hidden = off.has(id);
  const words = id === "caption" ? ["Show captions", "Hide captions"] : ["Unmute", "Mute"];
  const [On, Off] = id === "caption" ? [IconEye, IconEyeOff] : [IconVolume, IconVolumeOff];
  return {
    title: name,
    hint: `Ask about ${name.toLowerCase()}`,
    ask: p.ask,
    items: tidy([
      canHide(id) && {
        label: words[hidden ? 0 : 1],
        icon: icon(hidden ? On : Off),
        run: () => setShown(p, id, hidden),
      },
      ...(id === "film" || id === "mic" || id === "system" ? [] : allOf(p, id)),
    ]),
  };
}
