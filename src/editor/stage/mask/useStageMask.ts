import { useEffect, useMemo, useState, type RefObject } from "react";
import { asMask, boxesOf, boxOp, pickedLook } from "./lookBoxes";
import { maskFrameAt } from "./maskFrame";
import { maskDraws, type MaskPx } from "./maskPreview";
import { useMaskDrag } from "./useMaskDrag";
import type { StageProps } from "../stageProps";
import type { EffectRegion, Rect4 } from "../../../shared/edit";

export interface OtherBox {
  n: number;
  box: MaskPx;
  onDown: (e: React.PointerEvent) => void;
}

export function pickedMask(effects: EffectRegion[], sel: string | null, tOut: number): EffectRegion | null {
  const pieces = effects.filter((e) => e.id === sel && e.kind !== "spotlight");
  return pieces.find((e) => e.start_ms <= tOut && tOut < e.end_ms) ?? pieces[0] ?? null;
}

export function useStageMask(
  p: StageProps,
  canvasW: number,
  canvasH: number,
  tOut: number,
  dirtyRef: RefObject<boolean>,
  arranging: boolean,
) {
  const selMask = pickedMask(p.effects, p.sel, tOut);
  const off = p.moveMode || arranging || p.aimMode || !!p.picking.pick;
  const look = off || selMask ? null : pickedLook(p.looks, p.sel, tOut);
  const boxes = boxesOf(look);
  const [active, setActive] = useState(0);
  const count = boxes.length;
  useEffect(() => setActive(Math.max(0, count - 1)), [count, p.sel]);
  const at = Math.min(active, Math.max(0, count - 1));
  const lookMask = look && boxes[at] ? asMask(look, boxes[at]) : null;
  // INVARIANT: the overlay is off (`off` above) in the two states where the painter does not draw
  // this frame: move mode, which adds a drag pose, and arranging, which draws one layout alone.
  // In every other state this frame must stay identical to drawCompositeFrame's.
  const frame = useMemo(
    () => maskFrameAt(p, tOut, canvasW, canvasH, null),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [
      p.track,
      p.layout,
      p.layoutPresets,
      p.layoutSegs,
      p.cameraMoves,
      p.zooms,
      p.zoomSettings,
      tOut,
      canvasW,
      canvasH,
    ],
  );
  const drag = useMaskDrag({
    effect: off ? null : (selMask ?? lookMask),
    layout: frame.layout,
    cam: frame.cam,
    canvasW,
    canvasH,
    tOut,
    defaultDim: p.clickfx.spotlight_dim,
    dirtyRef,
    onCommit: (id, rect) => void p.onApply(look ? boxOp(look, at, rect) : { op: "update_effect", id, rect }),
  });
  const { layout, cam } = frame;
  const boxFor = (rect: Rect4) => maskDraws([asMask(look!, rect)], layout, cam, canvasW, canvasH, tOut, 0)[0];
  const others = boxes.flatMap((rect, i): OtherBox[] => {
    const box = i === at ? undefined : boxFor(rect);
    const onDown = (e: React.PointerEvent) => {
      setActive(i);
      drag.onHandleDown(e, "move", rect);
    };
    return box ? [{ n: i + 1, box, onDown }] : [];
  });
  return { ...drag, others, n: count > 1 ? at + 1 : null, frame };
}
