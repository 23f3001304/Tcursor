import { StageGuides } from "../StageGuides";
import type { MaskPx } from "./maskPreview";
import type { MaskHandle } from "./useMaskDrag";
import type { OtherBox } from "./useStageMask";

const HANDLES: MaskHandle[] = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];

export function MaskOverlay({
  box,
  canvasW,
  canvasH,
  guideX,
  guideY,
  onHandleDown,
  others = [],
  n = null,
}: {
  box: MaskPx;
  canvasW: number;
  canvasH: number;
  guideX: number | null;
  guideY: number | null;
  onHandleDown: (e: React.PointerEvent, handle: MaskHandle) => void;
  others?: readonly OtherBox[];
  n?: number | null;
}) {
  const pct = (v: number, of: number) => `${(v / Math.max(1, of)) * 100}%`;
  const place = ({ mn, mx }: MaskPx) => ({
    left: pct(mn[0], canvasW),
    top: pct(mn[1], canvasH),
    width: pct(mx[0] - mn[0], canvasW),
    height: pct(mx[1] - mn[1], canvasH),
  });
  return (
    <div className="e-over">
      {others.map((o) => (
        <div key={o.n} className="e-grab rest" style={place(o.box)} onPointerDown={o.onDown}>
          <b>{o.n}</b>
        </div>
      ))}
      <div
        className="e-grab"
        style={place(box)}
        title="Drag to move it, or pull a handle to resize it"
        onPointerDown={(e) => onHandleDown(e, "move")}
      >
        {n !== null && <b>{n}</b>}
        {HANDLES.map((h) => (
          <i key={h} className={h} onPointerDown={(e) => onHandleDown(e, h)} />
        ))}
      </div>
      <StageGuides x={guideX} y={guideY} />
    </div>
  );
}
