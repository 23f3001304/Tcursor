import type { MenuPoint, MenuSpec } from "../../menu/types";
import type { ShellProps } from "../../shell/shellProps";
import { selectedClip } from "../../model/selected";
import type { Hit } from "../engine/pointer/hit";
import type { TrackId } from "../model/blocks";
import { clipMenu } from "./clipMenu";
import { placeMenu } from "./placeMenu";
import { withPicks } from "./withPicks";

export function menuAt(
  p: ShellProps,
  hit: Hit | null,
  track: TrackId | null,
  t: number,
  at: MenuPoint,
): MenuSpec {
  const id = hit?.block.id;
  if (!id || !selectedClip(p.doc, id)) return placeMenu(p, track, t, at);
  return clipMenu(p.picks.picks.includes(id) ? p : withPicks(p, [id]), t);
}
