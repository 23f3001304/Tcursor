import type { CamZoomAction, EditOp, Zoom, ZoomTarget } from "../../../shared/edit";
import type { GraphInput } from "../../motion/graph/graphModel";
import type { PatchOf } from "../parts/item";

export function zoomGraphInput(zoom: Zoom, zooms: readonly Zoom[]): GraphInput {
  const before = zooms
    .filter((z) => z.end_ms <= zoom.start_ms && z.id !== zoom.id)
    .sort((a, b) => b.end_ms - a.end_ms)[0];
  const after = zooms
    .filter((z) => z.start_ms >= zoom.end_ms && z.id !== zoom.id)
    .sort((a, b) => a.start_ms - b.start_ms)[0];
  return {
    lane: "zoom",
    startMs: zoom.start_ms,
    endMs: zoom.end_ms,
    peak: zoom.scale,
    rampIn: { easing: zoom.easing, durMs: zoom.zoom_in_ms },
    rampOut: { easing: zoom.easing_out ?? zoom.easing, durMs: zoom.zoom_out_ms },
    prev: before
      ? { endMs: before.end_ms, easingOut: before.easing_out ?? before.easing, durMs: before.zoom_out_ms }
      : null,
    next: after ? { startMs: after.start_ms, easingIn: after.easing, durMs: after.zoom_in_ms } : null,
  };
}

export type TargetMode = "cursor" | "spot";
export const targetMode = (t: ZoomTarget): TargetMode => (t === "cursor" ? "cursor" : "spot");

export function targetForMode(mode: TargetMode, current: ZoomTarget): ZoomTarget {
  if (mode === "cursor") return "cursor";
  return typeof current === "object" ? current : { fixed: { x: 0.5, y: 0.5 } };
}

export const CAMERA_ACTIONS: { id: string; label: string; title: string; value: CamZoomAction | null }[] = [
  { id: "usual", label: "Camera as usual", title: "Uses the zoom settings", value: null },
  { id: "stay", label: "Camera stays", title: "Keeps its size and place", value: "stay" },
  {
    id: "shrink",
    label: "Camera shrinks",
    title: "Gets smaller while zoomed",
    value: { shrink: { to: 0.62 } },
  },
  { id: "hide", label: "Camera hides", title: "Leaves while zoomed", value: "hide" },
];

export function cameraActionId(now: CamZoomAction | null | undefined): string {
  if (now === null || now === undefined) return "usual";
  return typeof now === "string" ? now : "shrink";
}

export function zoomScopedSeekMs(nowMs: number, startMs: number, endMs: number): number | null {
  if (nowMs >= startMs && nowMs <= endMs) return null;
  return Math.round((startMs + endMs) / 2);
}

export function matchOps(zoom: Zoom, zooms: readonly Zoom[]): EditOp[] {
  const out = zoom.easing_out ?? zoom.easing;
  const camera = zoom.cam_action ?? null;
  return zooms.flatMap((z): EditOp[] => {
    if (z.id === zoom.id) return [];
    const patch: PatchOf<"update_zoom"> = {
      ...(z.scale !== zoom.scale && { scale: zoom.scale }),
      ...((z.easing !== zoom.easing || (z.easing_out ?? z.easing) !== out) && {
        easing: zoom.easing,
        easing_out: out,
      }),
      ...(z.zoom_in_ms !== zoom.zoom_in_ms && { zoom_in_ms: zoom.zoom_in_ms }),
      ...(z.zoom_out_ms !== zoom.zoom_out_ms && { zoom_out_ms: zoom.zoom_out_ms }),
      ...(zoom.target === "cursor" && z.target !== "cursor" && { target: "cursor" as const }),
    };
    const ops: EditOp[] = [];
    if (Object.keys(patch).length) ops.push({ op: "update_zoom", id: z.id, ...patch });
    if (JSON.stringify(z.cam_action ?? null) !== JSON.stringify(camera))
      ops.push({ op: "set_zoom_cam_action", id: z.id, action: camera });
    return ops;
  });
}
