import type { KeyboardEvent, PointerEvent } from "react";
import { IconMinus, IconPlus } from "@tabler/icons-react";
import { Btn } from "../../controls/Controls";
import type { Engine } from "../engine/Engine";
import type { Look } from "../engine/state";

const STEP = 1.6;
const KNOB = 8;
const KEYS: Record<string, number> = { ArrowRight: 0.05, ArrowUp: 0.05, ArrowLeft: -0.05, ArrowDown: -0.05 };

export function zoomLine(line: Engine | null, by: number): void {
  if (!line) return;
  line.view.zoomTo(line.view.toScale * by, line.time());
  line.wake();
}

export function ZoomControl({ line, look }: { line: Engine | null; look: Look }) {
  const set = (share: number) => {
    line?.view.zoomToShare(share, line.time());
    line?.wake();
  };
  const slide = (e: PointerEvent<HTMLElement>) => {
    const b = e.currentTarget.getBoundingClientRect();
    set((e.clientX - b.left - KNOB) / (b.width - KNOB * 2));
  };
  const key = (e: KeyboardEvent) => {
    const by = KEYS[e.key];
    if (!by) return;
    e.preventDefault();
    e.stopPropagation();
    set(look.share + by);
  };
  return (
    <div className="e-tools-r">
      {!look.whole && (
        <Btn kind="fit" title="Show the whole recording" onClick={() => set(0)}>
          Show all
        </Btn>
      )}
      <Btn
        label="Show more of the recording"
        title="Show more of the recording (-)"
        icon={<IconMinus size={16} />}
        disabled={look.whole}
        onClick={() => zoomLine(line, 1 / STEP)}
      />
      <div
        className="e-wide"
        role="slider"
        tabIndex={0}
        aria-label="Timeline zoom"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(look.share * 100)}
        onKeyDown={key}
        onPointerDown={(e) => {
          if (e.button) return;
          e.currentTarget.setPointerCapture(e.pointerId);
          slide(e);
        }}
        onPointerMove={(e) => {
          if (e.currentTarget.hasPointerCapture(e.pointerId)) slide(e);
        }}
      >
        <i style={{ left: `calc(${KNOB}px + (100% - ${KNOB * 2}px) * ${look.share})` }} />
      </div>
      <Btn
        label="Show more detail"
        title="Show more detail (+)"
        icon={<IconPlus size={16} />}
        disabled={look.share > 0.99}
        onClick={() => zoomLine(line, STEP)}
      />
    </div>
  );
}
