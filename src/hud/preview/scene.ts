import type { CamCorner, ModeAppearance } from "../settings/settings";
import type { ModeKey } from "../preferences/appearanceFields";

const W = 1920;
const H = 1080;

export interface Panel {
  x: number;
  y: number;
  w: number;
  h: number;
  radius: number;
}

export interface Scene {
  screen: Panel | null;
  cam: Panel | null;
}

const centred = (w: number, h: number, radius: number): Panel => ({
  x: (W - w) / 2,
  y: (H - h) / 2,
  w,
  h,
  radius,
});

function fit(aspect: number, w: number, h: number) {
  return w / h > aspect ? { w: h * aspect, h } : { w, h: w / aspect };
}

function camRadius(ma: ModeAppearance, w: number, h: number): number {
  const short = Math.min(w, h);
  if (ma.cam_shape === "circle") return short / 2;
  return ma.cam_shape === "rounded" ? ma.cam_radius * short : 0;
}

function inCorner(corner: CamCorner, ma: ModeAppearance, w: number, h: number) {
  const [mx, my] = [ma.cam_margin_x * W, ma.cam_margin_y * H];
  return {
    x: corner.endsWith("left") ? mx : W - w - mx,
    y: corner.startsWith("top") ? my : H - h - my,
  };
}

export function sceneOf(mode: ModeKey, ma: ModeAppearance, aspect: number): Scene {
  const pad = ma.pad * W;
  const round = (w: number, h: number) => Math.min(ma.screen_radius * H, Math.min(w, h) / 2);
  const whole = fit(aspect, W - pad * 2, H - pad * 2);
  const [sw, sh] = [whole.w * ma.screen_size, whole.h * ma.screen_size];
  const screen = centred(sw, sh, round(sw, sh));
  const size = ma.cam_size * H;

  if (mode === "screen_only") return { screen, cam: null };
  if (mode === "screen") {
    const w = ma.cam_aspect === "wide" ? (size * 16) / 9 : size;
    return {
      screen,
      cam: { ...inCorner(ma.cam_corner, ma, w, size), w, h: size, radius: camRadius(ma, w, size) },
    };
  }
  if (mode === "presenter") {
    const col = (W - pad * 3) / 2;
    const side = Math.min(col, H - pad * 2);
    const box = fit(aspect, col, H - pad * 2);
    return {
      cam: { x: pad, y: (H - side) / 2, w: side, h: side, radius: camRadius(ma, side, side) },
      screen: {
        x: pad * 2 + col + (col - box.w) / 2,
        y: (H - box.h) / 2,
        ...box,
        radius: round(box.w, box.h),
      },
    };
  }
  const cam = centred(size, size, camRadius(ma, size, size));
  if (mode === "camera_only") return { screen: null, cam };
  const small = { w: sw * 0.3, h: (sw * 0.3) / aspect };
  return {
    cam,
    screen: { ...small, ...inCorner("bottom_left", ma, small.w, small.h), radius: round(small.w, small.h) },
  };
}

export const placed = (p: Panel) => ({
  left: `${(p.x / W) * 100}%`,
  top: `${(p.y / H) * 100}%`,
  width: `${(p.w / W) * 100}%`,
  height: `${(p.h / H) * 100}%`,
  borderRadius: `${(p.radius / H) * 100}cqh`,
});
