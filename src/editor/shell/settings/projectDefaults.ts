import type { InterfaceSettings, MotionSettings, ZoomSettings } from "../../../hud/settings/settings";

export const DEFAULT_ZOOM: ZoomSettings = {
  enabled: true,
  target_scale: 2.2,
  hold_ms: 2200,
  smoothness: 0.1,
  clicks: 1,
  camera_shrink: true,
  camera_shrink_min: 0.62,
  smart_hold: true,
  smart_follow: false,
  cam_zoom_default: null,
  camera_smoothing_ms: 0,
  auto_apply: false,
};

export const DEFAULT_MOTION: MotionSettings = {
  preset: "soft",
  easing: "smooth",
  easing_out: "smooth",
};

export const DEFAULT_EXTRAS: Pick<InterfaceSettings, "accent" | "ai_choreography"> = {
  accent: [239, 68, 68],
  ai_choreography: false,
};
