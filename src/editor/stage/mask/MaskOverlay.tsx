import { StageGuides } from "../StageGuides";
import type { MaskPx } from "./maskPreview";
import type { MaskHandle } from "./useMaskDrag";

const HANDLES: MaskHandle[] = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];

export function MaskOverlay({
  box,
  canvasW,
  canvasH,
  guideX,
  guideY,
  onHandleDown,
}: {
  box: MaskPx;
  canvasW: number;
  canvasH: number;
  guideX: number | null;
  guideY: number | null;
  onHandleDown: (e: React.PointerEvent, handle: MaskHandle) => void;
}) {
  const pct = (v: number, of: number) => `${(v / Math.max(1, of)) * 100}%`;
  return (
    <div className="e-over">
      <div
        className="e-grab"
        style={{
          left: pct(box.mn[0], canvasW),
          top: pct(box.mn[1], canvasH),
          width: pct(box.mx[0] - box.mn[0], canvasW),
          height: pct(box.mx[1] - box.mn[1], canvasH),
        }}
        title="Drag to move it, or pull a handle to resize it"
        onPointerDown={(e) => onHandleDown(e, "move")}
      >
        {HANDLES.map((h) => (
          <i key={h} className={h} onPointerDown={(e) => onHandleDown(e, h)} />
        ))}
      </div>
      <StageGuides x={guideX} y={guideY} />
    </div>
  );
}
