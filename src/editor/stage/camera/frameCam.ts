import type { PreviewLayout } from "../../../shared/ipc";
import type { CameraMove, Zoom } from "../../../shared/edit";
import type { ZoomSettings } from "../../../hud/settings/settings";
import { lerpN } from "../canvas/sourceSpans";
import { camMoveAt, camMoveHold, liveCamPose, overrideCamPanel, type CamPose } from "./cameraMoves";
import { actedCam } from "./camZoomAction";

export function frameCamLayout(
  base: PreviewLayout | null,
  t: number,
  scale: number,
  moves: CameraMove[],
  drag: CamPose | null,
  zooms: Zoom[],
  zoom: ZoomSettings,
  ow: number,
  oh: number,
): PreviewLayout | null {
  if (!base?.cam) return base;
  const layoutAlpha = base.camAlpha ?? 1;
  const acted = actedCam({ cam: base.cam, alpha: layoutAlpha }, base.screen[2], zooms, zoom, t, scale);
  const pose = drag ?? camMoveAt(moves, t, liveCamPose(acted.cam, ow, oh));
  if (!pose) return { ...base, cam: acted.cam, camAlpha: acted.alpha };
  return {
    ...base,
    cam: overrideCamPanel(acted.cam, pose, ow, oh),
    camAlpha: lerpN(acted.alpha, layoutAlpha, drag ? 1 : camMoveHold(moves, t)),
  };
}
