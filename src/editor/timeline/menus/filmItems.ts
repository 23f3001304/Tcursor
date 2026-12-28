import {
  IconEar,
  IconGauge,
  IconPlayerSkipBack,
  IconPlayerSkipForward,
  IconScissors,
  IconSquarePlus,
} from "@tabler/icons-react";
import { tidy, type MenuItem } from "../../menu/types";
import type { ShellProps } from "../../shell/shellProps";
import { TRIM_IN, TRIM_OUT, type Span } from "../model/blocks";
import { lengthOf } from "../model/quiet";
import { addEffect } from "./effects/addEffect";
import { addGraphic } from "./effects/addGraphic";
import { addSound } from "./effects/addSound";
import { changeOver } from "./effects/changeOver";
import { SPEEDS } from "./kindItems";
import { choices, icon } from "./parts";

const PIECE_MS = 4000;
const NEAR_QUIET_MS = 300;
const secs = (ms: number) => `${(ms / 1000).toFixed(1)} s`;

export function quietAll(p: ShellProps): MenuItem[] {
  const n = p.quiet.length;
  if (!n) return [];
  return [
    {
      label: n > 1 ? `Cut all ${n} quiet parts` : "Cut the quiet part",
      icon: icon(IconEar),
      more: secs(lengthOf(p.quiet)),
      run: () => void p.auto.cutQuiet(),
    },
  ];
}

function edgeItem(p: ShellProps, t: number, which: "start" | "end"): MenuItem | null {
  if (p.doc.clips.length) return null;
  const id = which === "start" ? TRIM_IN : TRIM_OUT;
  const run = () => {
    const from = p.edits.blocks().find((b) => b.id === id)!;
    const to = which === "start" ? { ...from, e: t } : { ...from, s: t };
    void p.edits.change([{ from, to }]);
  };
  const I = which === "start" ? IconPlayerSkipBack : IconPlayerSkipForward;
  return { label: `${which === "start" ? "Start" : "End"} the video here`, icon: icon(I), run };
}

export function filmItems(p: ShellProps, t: number, add: MenuItem): MenuItem[] {
  const quiet = p.quiet.find((q) => t >= q.s - NEAR_QUIET_MS && t <= q.e + NEAR_QUIET_MS);
  const part: Span = quiet ?? { s: Math.round(t), e: Math.round(Math.min(p.dur, t + PIECE_MS)) };
  const [start_ms, end_ms] = [part.s, part.e];
  return tidy([
    add,
    addEffect(p, t),
    addGraphic(p, t),
    addSound(p, t),
    changeOver(p, t),
    {
      label: "Add a scene here",
      icon: icon(IconSquarePlus),
      more: secs(PIECE_MS),
      run: () => void p.edits.addRun({ op: "add_scene", at_ms: Math.round(t), ms: PIECE_MS }),
    },
    p.edits.canSplit(t) && {
      label: "Split here",
      icon: icon(IconScissors),
      keys: "S",
      run: () => void p.edits.split(t),
    },
    "-",
    {
      label: quiet ? "Cut this quiet part" : "Cut out a piece here",
      icon: icon(IconScissors),
      more: secs(end_ms - start_ms),
      run: () => void p.edits.addRun({ op: "add_cut", start_ms, end_ms }),
    },
    {
      label: quiet ? "Speed up this quiet part" : "Change the speed here",
      icon: icon(IconGauge),
      sub: choices(
        SPEEDS,
        undefined,
        (factor) => void p.edits.addRun({ op: "set_speed", start_ms, end_ms, factor }),
      ),
    },
    ...quietAll(p),
    "-",
    edgeItem(p, t, "start"),
    edgeItem(p, t, "end"),
  ]);
}
