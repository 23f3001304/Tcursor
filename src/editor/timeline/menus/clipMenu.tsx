import {
  IconCopy,
  IconPlayerSkipForward,
  IconRotateClockwise,
  IconScissors,
  IconSelectAll,
  IconTrash,
} from "@tabler/icons-react";
import type { EditOp, Zoom } from "../../../shared/edit";
import { tidy, type MenuItem, type MenuSpec } from "../../menu/types";
import { nounOf, type Picked } from "../../model/selected";
import type { ShellProps } from "../../shell/shellProps";
import { oneOp } from "../model/blockOps";
import { NO_COPY, type Block } from "../model/blocks";
import { freeRow } from "../model/place";
import { changeOver } from "./effects/changeOver";
import { kindItems } from "./kindItems";
import { icon } from "./parts";

function cutItems(p: ShellProps, many: boolean, end: number): MenuItem[] {
  const all = p.doc.cuts.map((c) => c.id);
  const back = icon(IconRotateClockwise);
  return tidy([
    {
      label: many ? "Bring these parts back" : "Bring this part back",
      icon: back,
      keys: "Del",
      run: () => void p.edits.remove(),
    },
    !many &&
      all.length > 1 && {
        label: `Bring back all ${all.length}`,
        icon: icon(IconSelectAll),
        run: () => void p.edits.remove(all),
      },
    !many && changeOver(p, end),
  ]);
}

function wholeVideo(p: ShellProps, b: Block): MenuItem | null {
  if (b.track !== "effect" || b.kind === "look" || (b.s === 0 && b.e === p.dur)) return null;
  const run = () => {
    const others = p.edits.blocks().filter((o) => o.track === "effect" && o.id !== b.id);
    const to = { ...b, s: 0, e: p.dur, row: freeRow({ s: 0, e: p.dur }, others) };
    void p.edits.change([{ from: b, to }]);
  };
  return { label: "Keep on for the whole video", icon: icon(IconPlayerSkipForward), run };
}

export function zoomsLike(z: Zoom, all: readonly Zoom[]): EditOp[] {
  const { scale, easing, zoom_in_ms, zoom_out_ms } = z;
  const easing_out = z.easing_out ?? easing;
  return all
    .filter((o) => o.id !== z.id)
    .map((o) => ({ op: "update_zoom", id: o.id, scale, easing, easing_out, zoom_in_ms, zoom_out_ms }));
}

export function clipMenu(p: ShellProps, t: number): MenuSpec {
  const { picked } = p.picks;
  if (!picked) return { title: "", hint: "", items: [] };
  const { first, hits, same, label } = picked as Picked;
  const one = hits.length === 1;
  const noun = nounOf(picked);
  const spec = (items: MenuItem[]): MenuSpec => ({
    title: label,
    hint: one ? `Change this ${noun}` : `Change these ${noun}`,
    ask: p.ask,
    items,
  });
  if (same && first.kind === "cut") return spec(cutItems(p, !one, first.cut.end_ms));

  const blocks = p.edits.blocks();
  const b = one ? blocks.find((q) => q.id === p.picks.sel) : undefined;
  const { zooms, clips } = p.doc;
  const lastClip = first.kind === "clip" && clips.length < 2;
  return spec(
    tidy([
      ...(same ? kindItems(p, picked) : []),
      same && first.kind === "clip" && changeOver(p, t),
      "-",
      p.edits.canSplit(t) && {
        label: "Split here",
        icon: icon(IconScissors),
        keys: "S",
        run: () => void p.edits.split(t),
      },
      !hits.every((h) => NO_COPY.has(h.kind) || (h.kind === "look" && h.look.whole)) && {
        label: "Duplicate",
        icon: icon(IconCopy),
        keys: "Ctrl D",
        run: () => void p.edits.duplicate(),
      },
      b && wholeVideo(p, b),
      one &&
        first.kind === "zoom" &&
        zooms.length > 1 && {
          label: `Make all ${zooms.length} zooms like this`,
          icon: icon(IconSelectAll),
          run: () => void p.edits.run(oneOp(zoomsLike(first.zoom, zooms))),
        },
      "-",
      !lastClip && {
        label: same && first.kind === "speed" ? "Back to normal speed" : "Delete",
        icon: icon(IconTrash),
        keys: "Del",
        bad: true,
        run: () => void p.edits.remove(),
      },
    ]),
  );
}
