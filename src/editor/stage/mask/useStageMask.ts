import { useMemo, type RefObject } from "react";
import { maskFrameAt } from "./maskFrame";
import { useMaskDrag } from "./useMaskDrag";
import type { StageProps } from "../stageProps";
import type { EffectRegion } from "../../../shared/edit";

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
  const off = p.moveMode || arranging || p.aimMode;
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
  return useMaskDrag({
    effect: off ? null : selMask,
    layout: frame.layout,
    cam: frame.cam,
    canvasW,
    canvasH,
    tOut,
    defaultDim: p.clickfx.spotlight_dim,
    dirtyRef,
    onCommit: (id, rect) => void p.onApply({ op: "update_effect", id, rect }),
  });
}
