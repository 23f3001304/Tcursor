import type { EditDoc, EditOp } from "../../../shared/edit";
import { StageGuides } from "../StageGuides";
import type { StageProps } from "../stageProps";
import type { WordBox } from "./useWordBoxes";
import type { Pt } from "./drag/frameMath";
import { useWordsDrag, type Grip } from "./drag/useWordsDrag";

const CORNERS = ["tl", "tr", "bl", "br"] as const;

function WordsFrame({
  box,
  canvas,
  onApply,
  onWords,
}: {
  box: WordBox;
  canvas: Pt;
  onApply: (op: EditOp) => Promise<EditDoc | null>;
  onWords: () => void;
}) {
  const { middle, half, turn, guides, grip, said, onDown } = useWordsDrag(box, canvas, onApply);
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
        title={grip ? undefined : "Drag to move it, double click to change the words"}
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

export function PickedWords({
  boxes,
  canvas,
  p,
}: {
  boxes: readonly WordBox[];
  canvas: Pt;
  p: Pick<StageProps, "sel" | "onApply" | "onWords">;
}) {
  const box = boxes.find((b) => b.id === p.sel);
  if (!box) return null;
  return <WordsFrame key={box.id} box={box} canvas={canvas} onApply={p.onApply} onWords={p.onWords} />;
}
