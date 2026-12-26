import { IconX } from "@tabler/icons-react";
import type { CameraMove, LayoutSeg } from "../../../shared/edit";
import type { PanelRectDto } from "../../../shared/ipc";
import { StageGuides } from "../StageGuides";
import { VISIBLE_ALPHA, type Corner, type PanelKind, type Panels } from "./arrangeMath";

const CORNERS: Corner[] = ["tl", "tr", "bl", "br"];
const NAME: Record<PanelKind, string> = { screen: "Screen", cam: "Camera" };

export function ArrangeOverlay({
  seg,
  panels,
  camMoves,
  guideX,
  guideY,
  active,
  onPanelDown,
  onHideCam,
}: {
  seg: LayoutSeg;
  panels: Panels;
  camMoves: CameraMove[];
  guideX: number | null;
  guideY: number | null;
  active: PanelKind | null;
  onPanelDown: (e: React.PointerEvent, panel: PanelKind, corner: Corner | null) => void;
  onHideCam: () => void;
}) {
  const kfs = camMoves.filter((m) => m.t_ms >= seg.start_ms && m.t_ms < seg.end_ms);
  const canHideCam = panels.screen.alpha > VISIBLE_ALPHA;
  const frame = (kind: PanelKind, p: PanelRectDto) => (
    <div
      className={`e-grab${active === kind ? " drag" : ""}`}
      style={{
        left: `${p.rect[0] * 100}%`,
        top: `${p.rect[1] * 100}%`,
        width: `${p.rect[2] * 100}%`,
        height: `${p.rect[3] * 100}%`,
      }}
      title={`Drag to move the ${NAME[kind].toLowerCase()}, or pull a corner to resize it`}
      onPointerDown={(e) => onPanelDown(e, kind, null)}
    >
      {CORNERS.map((c) => (
        <i key={c} className={c} onPointerDown={(e) => onPanelDown(e, kind, c)} />
      ))}
      <span className="e-tag">
        {NAME[kind]}
        {active === kind && <b>{Math.round(p.rect[2] * 100)}%</b>}
        {kind === "cam" && canHideCam && (
          <button
            type="button"
            title="Hide the camera in this layout"
            aria-label="Hide the camera in this layout"
            onPointerDown={(e) => e.stopPropagation()}
            onClick={onHideCam}
          >
            <IconX size={13} />
          </button>
        )}
      </span>
    </div>
  );

  return (
    <div className="e-over">
      {panels.screen.alpha > VISIBLE_ALPHA && frame("screen", panels.screen)}
      {panels.cam.alpha > VISIBLE_ALPHA && frame("cam", panels.cam)}
      {kfs.map((m) => (
        <i key={m.id} className="e-spot" style={{ left: `${m.x * 100}%`, top: `${m.y * 100}%` }} />
      ))}
      <StageGuides x={guideX} y={guideY} />
      {kfs.length > 0 && <p className="e-tag">The dots are your camera spots</p>}
    </div>
  );
}
