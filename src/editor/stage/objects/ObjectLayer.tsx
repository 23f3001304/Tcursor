import { useEffect, useRef, useState, type PointerEvent, type RefObject } from "react";
import type { Rect4 } from "../../../shared/edit";
import type { Picking } from "../../hooks/input/usePicking";
import { pastDragThreshold } from "../../util/dragThreshold";
import { asMask } from "../mask/lookBoxes";
import type { MaskFrame } from "../mask/maskFrame";
import { MaskOverlay } from "../mask/MaskOverlay";
import { useMaskDrag } from "../mask/useMaskDrag";
import { litAt, shapeOf, shineOn, type Light, type Shape } from "./light";
import { boxBetween, camPanel, camPlace, isOn, screenPlace, shareAt, type Spot } from "./place";
import "./objects.css";

const HIGH = 1080;
const NO_ROUND = 0;

interface Props {
  picking: Picking;
  frame: MaskFrame;
  canvas: Spot;
  // The moment in the recording and in the finished video.
  timeMs: number;
  tOut: number;
  dirtyRef: RefObject<boolean>;
}

function useShape(src: string | null): Shape | null {
  const [shape, setShape] = useState<Shape | null>(null);
  useEffect(() => {
    setShape(null);
    if (!src) return;
    let live = true;
    const img = new Image();
    img.onload = () => live && setShape(shapeOf(img));
    img.src = src;
    return () => void (live = false);
  }, [src]);
  return shape;
}

function hintFor({ pick }: Picking, here: boolean): string {
  if (!pick) return "";
  if (pick.busy) return "Looking for its shape";
  if (pick.why) return pick.why;
  if (!pick.draft || !here) return "Click it, or drag a box around it";
  if (pick.draft.kind === "box") return "Pull the sides to where they belong";
  if (pick.draft.kind === "person") return "This is you, hair and hands too";
  return "Click what is missing, or what is too much";
}

// Lies over the stage while somebody shows what an effect is for.
export function ObjectLayer({ picking, frame, canvas: [w, h], timeMs, tOut, dirtyRef }: Props) {
  const pick = picking.pick!;
  const { draft } = pick;
  const shape = useShape(pick.shape);
  const sheet = useRef<HTMLCanvasElement>(null);
  const from = useRef<{ at: Spot; client: Spot } | null>(null);
  const [drawn, setDrawn] = useState<Rect4 | null>(null);
  const place = screenPlace(frame, w, h);
  const panel = camPanel(frame, w, h);
  const here = !!draft && draft.at_ms === Math.round(timeMs);

  const box = drawn ?? (here && draft.kind === "box" ? draft.rect : undefined);
  const own = { id: "object", start_ms: 0, end_ms: Number.MAX_SAFE_INTEGER };
  const drag = useMaskDrag({
    effect: box ? asMask(own, box) : null,
    ...frame,
    canvasW: w,
    canvasH: h,
    tOut,
    defaultDim: 0,
    dirtyRef,
    onCommit: (_id, rect) => picking.box(rect),
  });

  const ofBox = (): Light | null => {
    if (!drag.box) return null;
    const { mn, mx } = drag.box;
    const round = drawn ? NO_ROUND : ((draft?.round ?? 0) / HIGH) * place[3];
    return { kind: "box", at: [mn[0], mn[1], mx[0] - mn[0], mx[1] - mn[1]], round };
  };
  const ofShape = (): Light | null => {
    if (!here || !shape || draft.kind === "box") return null;
    const cam = draft.of === "cam";
    if (cam && !panel) return null;
    const at = cam ? camPlace(panel!.box, shape.size) : place;
    return { kind: "shape", img: shape.img, at, panel: cam ? panel : null };
  };
  const light = ofBox() ?? ofShape();
  useEffect(() => {
    const ctx = sheet.current?.getContext("2d");
    if (!ctx) return;
    if (light) shineOn(ctx, w, h, light);
    else ctx.clearRect(0, 0, w, h);
  });

  const spotOf = (e: PointerEvent<HTMLElement>): Spot => {
    const r = e.currentTarget.getBoundingClientRect();
    return [((e.clientX - r.left) / (r.width || 1)) * w, ((e.clientY - r.top) / (r.height || 1)) * h];
  };
  const click = (at: Spot) => {
    if (panel && isOn(shareAt(panel.box, at))) return draft?.of === "cam" ? undefined : picking.person();
    const share = shareAt(place, at);
    if (!isOn(share)) return;
    const taken = here && draft.of === "screen" && shape && litAt(shape, share);
    picking.point(share, !taken);
  };
  const onPointerDown = (e: PointerEvent<HTMLElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture?.(e.pointerId);
    from.current = { at: spotOf(e), client: [e.clientX, e.clientY] };
  };
  const onPointerMove = (e: PointerEvent<HTMLElement>) => {
    const f = from.current;
    if (!f || (!drawn && !pastDragThreshold(e.clientX - f.client[0], e.clientY - f.client[1]))) return;
    setDrawn(boxBetween(place, f.at, spotOf(e)));
  };
  const onPointerUp = () => {
    const f = from.current;
    from.current = null;
    if (!f) return;
    if (drawn) picking.box(drawn);
    else click(f.at);
    setDrawn(null);
  };

  const dots = here && draft.of === "screen" ? (draft.points ?? []) : [];
  return (
    <div
      className="e-over cut e-point"
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
    >
      <canvas ref={sheet} width={w} height={h} aria-hidden />
      {drag.box && (
        <MaskOverlay
          box={drag.box}
          canvasW={w}
          canvasH={h}
          guideX={drag.guideX}
          guideY={drag.guideY}
          onHandleDown={drag.onHandleDown}
        />
      )}
      {draft?.kind !== "box" &&
        dots.map(([x, y, on], i) => (
          <i
            key={i}
            className={`e-dot${on ? "" : " off"}`}
            style={{
              left: `${((place[0] + x * place[2]) / w) * 100}%`,
              top: `${((place[1] + y * place[3]) / h) * 100}%`,
            }}
          />
        ))}
      <p className={`e-tag${pick.busy ? " busy" : ""}`} role="status">
        {hintFor(picking, here)}
      </p>
    </div>
  );
}
