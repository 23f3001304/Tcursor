import { IconPlayerSkipBackFilled, IconPlayerSkipForwardFilled } from "@tabler/icons-react";
import { Btn } from "../../controls/Controls";
import { useTimeOf } from "../../model/timeStore";
import type { ShellProps } from "../../shell/shellProps";
import { outDurMs, outOf } from "../../../shared/math/remap";
import { clock } from "../../util/clock";
import type { Block } from "../model/blocks";
import { PlayMark } from "./PlayMark";
import { nextStop } from "./stops";

function Clock({ p }: { p: ShellProps }) {
  const now = useTimeOf((ms) => clock(outOf(p.map, ms)));
  return (
    <div className="e-clock" title="Time in the finished video">
      <span className="now">{now}</span>
      <span className="of">{clock(outDurMs(p.map))}</span>
    </div>
  );
}

export function Deck({ p, blocks }: { p: ShellProps; blocks: readonly Block[] }) {
  const jump = (by: 1 | -1) => {
    const t = nextStop(blocks, p.dur, p.timeMsRef.current, by);
    if (t === null) return;
    p.onSeek(t);
    p.line.current?.show({ s: t, e: t });
  };
  return (
    <div className="e-deck">
      <Btn label="Previous edit" icon={<IconPlayerSkipBackFilled size={16} />} onClick={() => jump(-1)} />
      <Btn
        kind="play"
        label={p.playing ? "Pause" : "Play"}
        title={p.playing ? "Pause (Space)" : "Play (Space)"}
        icon={<PlayMark playing={p.playing} />}
        onClick={p.onPlayToggle}
      />
      <Btn label="Next edit" icon={<IconPlayerSkipForwardFilled size={16} />} onClick={() => jump(1)} />
      <Clock p={p} />
    </div>
  );
}
