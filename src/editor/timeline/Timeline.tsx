import { useLayoutEffect, useMemo, useRef, type PointerEvent } from "react";
import type { ShellProps } from "../shell/shellProps";
import { SideBar, UpDownBar } from "./board/Bars";
import { Empties } from "./board/Empties";
import { Heads } from "./board/Heads";
import { NO_PARTS, placeParts, type Parts } from "./board/placeParts";
import { Tools } from "./bar/Tools";
import { blocksOf } from "./model/blocks";
import { tracksFor, withSounds } from "./model/tracks";
import { Quick } from "./quick/Quick";
import { useLine, useLook } from "./useLine";
import "./timeline.css";

export interface Grip {
  onPointerDown: (e: PointerEvent<HTMLElement>) => void;
  onDoubleClick: () => void;
}

export function Timeline({ p, grip }: { p: ShellProps; grip: Grip }) {
  const { doc, dur, sound, hasWebcam } = p;
  const blocks = useMemo(() => blocksOf(doc, dur), [doc, dur]);
  const parts = useRef<Parts>({ ...NO_PARTS });
  const { canvas, line, off } = useLine(p, blocks, (made) => placeParts(made, parts.current));
  const look = useLook(line);
  const tracks = useMemo(
    () =>
      tracksFor(
        withSounds(blocks, p.hints),
        { mic: !!sound.mic, system: !!sound.system, webcam: hasWebcam },
        look.carrying,
      ),
    [blocks, p.hints, sound, hasWebcam, look.carrying],
  );
  const { picked, from } = p.picks;
  useLayoutEffect(() => line?.wake());
  const bar = picked && from === "line" && !look.moving && !p.running;
  return (
    <section className="e-work" aria-label="Timeline">
      <div
        className="e-work-grip"
        role="separator"
        aria-orientation="horizontal"
        title="Drag to change the height"
        {...grip}
      />
      <Tools p={p} blocks={blocks} line={line} look={look} />
      <div className="e-tracks">
        <Heads p={p} line={line} tracks={tracks} off={off} inner={(el) => void (parts.current.heads = el)} />
        <div className="e-board">
          <canvas ref={canvas} aria-label="Timeline tracks" />
          <div className="e-under">
            <div ref={(el) => void (parts.current.over = el)}>
              <Empties p={p} blocks={blocks} tracks={tracks} look={look} />
            </div>
          </div>
          <div className="e-peek" ref={(el) => void (parts.current.peek = el)}>
            <i />
            <span />
          </div>
          <div className="e-line-tip" ref={(el) => void (parts.current.tip = el)} hidden />
          <UpDownBar line={line} parts={parts} />
          <div className="e-float" ref={(el) => void (parts.current.quick = el)}>
            {bar && <Quick key={p.picks.picks.join()} p={p} picked={picked} />}
          </div>
        </div>
        <SideBar line={line} parts={parts} />
      </div>
    </section>
  );
}
