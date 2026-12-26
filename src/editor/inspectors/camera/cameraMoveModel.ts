import type { CameraMove, CamMoveShape } from "../../../shared/edit";
import type { GraphInput } from "../../motion/graph/graphModel";
import { KF_BLEND_MS } from "../../stage/camera/cameraMoves";

export function camGraphInput(move: CameraMove, moves: readonly CameraMove[]): GraphInput {
  const before = moves.filter((m) => m.t_ms < move.t_ms).sort((a, b) => b.t_ms - a.t_ms)[0];
  const after = moves.filter((m) => m.t_ms > move.t_ms).sort((a, b) => a.t_ms - b.t_ms)[0];
  const startMs = before ? before.t_ms : Math.max(0, move.t_ms - KF_BLEND_MS);
  return {
    lane: "cam",
    startMs,
    endMs: move.t_ms,
    peak: 1,
    rampIn: { easing: move.easing, durMs: move.t_ms - startMs },
    rampOut: null,
    next: after ? { startMs: move.t_ms, easingIn: after.easing, durMs: after.t_ms - move.t_ms } : null,
  };
}

export const CAM_SHAPES: { value: CamMoveShape; label: string; title: string }[] = [
  { value: "layout", label: "Same", title: "The shape the layout gives it" },
  { value: "circle", label: "Circle", title: "A circle" },
  { value: "rounded", label: "Round", title: "Round corners" },
  { value: "rect", label: "Square", title: "Square corners" },
];
