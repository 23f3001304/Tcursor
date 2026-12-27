import type { MadeChange } from "../../shared/made/types";
import type { WordsChange } from "../../shared/words/types";

export type CamShape = "circle" | "rounded" | "rect";
export type CamCorner = "bottom_left" | "bottom_right" | "top_left" | "top_right";
export type CamAspect = "square" | "wide";
export interface CamRing {
  width: number;
  color: [number, number, number];
}
export interface ModeAppearance {
  pad: number;
  screen_size: number;
  screen_radius: number;
  cam_size: number;
  cam_shape: CamShape;
  cam_radius: number;
  cam_corner: CamCorner;
  cam_margin_x: number;
  cam_margin_y: number;
  cam_aspect: CamAspect;
  cam_ring: CamRing | null;
}
export interface AppearanceSettings {
  screen: ModeAppearance;
  screen_only: ModeAppearance;
  camera: ModeAppearance;
  camera_only: ModeAppearance;
  presenter: ModeAppearance;
}

export interface LayoutPreset {
  id: string;
  name: string;
  appearance: AppearanceSettings;
}
export type ThemeMode = "light" | "dark" | "system";

export interface InterfaceSettings {
  theme: ThemeMode;
  accent: [number, number, number];
  animated_brand: boolean;
  interface_effects: boolean;
  ai_choreography: boolean;
}
export type CursorStyle = "system" | "enhanced" | "hidden";

export type CursorBackStyle = "none" | "glass";
export interface CursorSettings {
  style: CursorStyle;
  size: number;
  smoothness: number;
  path_idealize: number;
  motion_blur: number;
  tilt: number;
  click_bounce: boolean;
  bounce_intensity: number;
  pack: string;
  back: CursorBackStyle;
}
export type ClickFxStyle = "none" | "ripple" | "pulse" | "glow" | "shockwave" | "particles" | "neon";
export type SpotlightMode = "classic" | "blur" | "halo" | "breathing" | "nebula" | "vignette";
export type VideoFxMode = "nebulawash" | "cinematicdim" | "screenfocus" | "colorpop";

export type CamZoomAction = { shrink: { to: number } } | "hide" | "stay";
export interface ZoomSettings {
  enabled: boolean;
  target_scale: number;
  hold_ms: number;
  smoothness: number;
  clicks: number;
  camera_shrink: boolean;
  camera_shrink_min: number;
  smart_hold: boolean;
  smart_follow: boolean;
  cam_zoom_default?: CamZoomAction | null;
  camera_smoothing_ms: number;
  auto_apply?: boolean;
}

export interface MotionSettings {
  preset: string;
  easing: string;
  easing_out: string;
}
export type GradePreset =
  "none" | "cinematic" | "noir" | "vintage" | "frost" | "golden" | "midnight" | "vivid" | "dreamy";
// How bright the recorded window and the webcam are: 1 as recorded.
export interface LightSettings {
  window: number;
  camera: number;
}

export interface GradeSettings {
  preset: GradePreset;
  exposure: number;
  contrast: number;
  vignette: number;
}
export interface ClickFxSettings {
  enabled: boolean;
  style: ClickFxStyle;
  color: [number, number, number];
  intensity: number;
  captions: boolean;
  spotlight: boolean;
  spotlight_dim: number;
  spotlight_radius: number;
  spotlight_feather: number;
  spotlight_mode: SpotlightMode;
  spotlight_tint: [number, number, number];
  video_fx_mode: VideoFxMode;
  spotlight_dim_camera: boolean;
}
export type CaptionPos = "bottom" | "top";
export type CaptionSize = "s" | "m" | "l";

export type CaptionAnim = "none" | "fade" | "rise" | "pop" | "words";
export interface CaptionStyle {
  enabled: boolean;
  position: CaptionPos;
  size: CaptionSize;
  pill: boolean;
  highlight: boolean;
  model: string;
  language: string;
  font_pct: number;
  text_color: [number, number, number];
  highlight_color: [number, number, number] | null;
  pill_color: [number, number, number];
  pill_alpha: number;
  animation: CaptionAnim;
  animation_ms: number;
}
export interface HotkeySettings {
  zoom_hold: string;
  layout_screen: string;
  layout_camera: string;
  layout_presenter: string;
  layout_screen_only: string;
  layout_camera_only: string;
  spotlight_hold: string;
  video_fx_hold: string;
}

export type BackgroundKind = "mesh" | "solid" | "gradient" | "image" | "video";
export interface BackgroundSettings {
  kind: BackgroundKind;
  solid: [number, number, number];
  gradient_from: [number, number, number];
  gradient_to: [number, number, number];
  gradient_angle_deg: number;
  blur: number;
  mesh: string;
  gradient_mid?: [number, number, number] | null;
  asset?: string | null;
  dim: number;
}
// A look, a movement or both of a text that the person has kept under a name.
export interface TextLook {
  id: string;
  name: string;
  words: WordsChange;
}
// An effect the person or the AI made, kept for other videos.
export interface OwnEffect {
  id: string;
  name: string;
  secs: number;
  made: MadeChange;
}
export interface Settings {
  zoom: ZoomSettings;
  clickfx: ClickFxSettings;
  hotkeys: HotkeySettings;
  appearance: AppearanceSettings;
  cursor: CursorSettings;
  ui: InterfaceSettings;
  audio_offset_ms: number;
  background: BackgroundSettings;
  audio_mic_volume: number;
  audio_sys_volume: number;
  ai_model: string;
  layout_presets: LayoutPreset[];
  text_looks?: TextLook[];
  own_effects?: OwnEffect[];
  captions: CaptionStyle;
  motion: MotionSettings;
  grade: GradeSettings;
  light: LightSettings;
}
