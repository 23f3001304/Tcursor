import type { RefObject } from "react";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { camKfRange, camMoveAt, shapeRound, type CamPose } from "../../stage/camera/cameraMoves";
import { camKeyframeAt, commitCamKeyframe, type CamKfPatch } from "../../stage/camera/camKeyframeAt";
import { useTimeStore } from "../../model/timeStore";

const ROUND = 0.12;
const MIDDLE = { x: 0.5, y: 0.5 };

export function useSpot(
  doc: EditDoc,
  draft: RefObject<CamPose | null>,
  stillSize: number,
  applyOp: (op: EditOp) => Promise<EditDoc | null>,
) {
  const time = useTimeStore();
  const moves = doc.camera_moves;
  const poseAt = (ms: number) => {
    const range = camKfRange(moves);
    return range ? camMoveAt(moves, Math.min(Math.max(ms, range[0]), range[1])) : null;
  };
  const read = (ms: number) => {
    const here = camKeyframeAt(moves, ms);
    return {
      here: here !== null,
      size: camMoveAt(moves, ms)?.size ?? stillSize,
      shape: here?.shape ?? ("layout" as const),
      roundness: here?.roundness ?? ROUND,
    };
  };
  const change = (patch: CamKfPatch) => {
    const ms = time.get();
    const now = read(ms);
    const d = draft.current;
    if (d) {
      const round = shapeRound(patch.shape ?? now.shape, patch.roundness ?? now.roundness) ?? undefined;
      draft.current = { ...d, size: patch.size ?? d.size, round };
    }
    const from = d ?? poseAt(ms) ?? { ...MIDDLE, size: now.size };
    void commitCamKeyframe(moves, ms, d ? { x: d.x, y: d.y, ...patch } : patch, from, applyOp);
  };
  const keep = () => {
    const ms = time.get();
    const p = draft.current ?? camMoveAt(moves, ms) ?? poseAt(ms) ?? { ...MIDDLE, size: stillSize };
    draft.current = null;
    void commitCamKeyframe(moves, ms, { x: p.x, y: p.y, size: p.size }, p, applyOp);
  };
  return { read, change, keep };
}
