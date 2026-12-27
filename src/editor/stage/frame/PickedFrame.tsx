import type { EditDoc, EditOp } from "../../../shared/edit";
import { StageGuides } from "../StageGuides";
import type { StageProps } from "../stageProps";
import type { Pt } from "../words/drag/frameMath";
import type { Held } from "./held";
import { useFrameDrag, type Grip } from "./useFrameDrag";

const CORNERS = ["tl", "tr", "bl", "br"] as const;

function Frame({
  held,
  canvas,
  onApply,
  onWords,
}: {
  held: Held;
  canvas: Pt;
  onApply: (op: EditOp) => Promise<EditDoc | null>;
  onWords: () => void;
}) {
  const { pose, guides, grip, said, onDown } = useFrameDrag(held, canvas, onApply);
  const { middle, half, turn } = pose;
  const down = (g: Grip) => (e: React.PointerEvent) => onDown(e, g);
  return (
    <div className="e-over">
      <div
        className={`e-grab e-wordbox${grip ? " drag" : ""}`}
        style={{
          left: `${((middle[0] - half[0]) / canvas[0]) * 100}%`,
          top: `${((middle[1] - half[1]) / canvas[1]) * 100}%`,
          width: `${((half[0] * 2) / canvas[0]) * 100}%`,
          height: `${((half[1] * 2) / canvas[1]) * 100}%`,
          rotate: `${turn}deg`,
        }}
        title={grip ? undefined : held.title}
        onPointerDown={down("move")}
        onClick={(e) => e.detail > 1 && onWords()}
      >
        {CORNERS.map((c) => (
          <i key={c} className={c} title="Pull to change the size" onPointerDown={down("size")} />
        ))}
        <i className="turn" title="Pull around to turn it" onPointerDown={down("turn")} />
      </div>
      {said && <span className="e-tag">{said}</span>}
      <StageGuides x={guides.x} y={guides.y} />
    </div>
  );
}

export function PickedFrame({
  all,
  canvas,
  p,
}: {
  all: readonly Held[];
  canvas: Pt;
  p: Pick<StageProps, "sel" | "onApply" | "onWords">;
}) {
  const held = all.find((b) => b.id === p.sel);
  if (!held) return null;
  return <Frame key={held.id} held={held} canvas={canvas} onApply={p.onApply} onWords={p.onWords} />;
}
