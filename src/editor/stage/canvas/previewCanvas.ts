import type { LightSettings } from "../../../hud/settings/settings";
import type { PreviewLayout } from "../../../shared/ipc";
import { FULL_SRC } from "./sourceSpans";
import { drawBackground, type StageBgState } from "./stageBg";
import {
  bright,
  coverDraw,
  drawRing,
  drawScreenPanel,
  frameSize,
  paintPanel,
  roundRect,
  type Frameable,
  type ScreenMix,
} from "./previewDraw";

export { coverDraw, drawScreenPanel, paintPanel, roundRect };
export type { ScreenMix };

export const AS_RECORDED: LightSettings = { window: 1, camera: 1 };

export interface DrawCam {
  scale: number;
  cx: number;
  cy: number;
  curx: number;
  cury: number;
}

export interface PreviewGeom {
  panel: [number, number, number, number];
  crop: [number, number, number, number];
  src: [number, number, number, number];
  screenAlpha: number;
  hasVideo: boolean;
}

export function drawPreview(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  screen: Frameable,
  webcam: HTMLVideoElement | null,
  cam: DrawCam,
  layout: PreviewLayout | null,
  bg: StageBgState | null,
  now: number,
  offscreen: HTMLCanvasElement,
  layer: HTMLCanvasElement,
  bgTimeMs?: number,
  mix: ScreenMix | null = null,
  light: LightSettings = AS_RECORDED,
): PreviewGeom | null {
  if (offscreen.width !== w) offscreen.width = w;
  if (offscreen.height !== h) offscreen.height = h;
  const octx = offscreen.getContext("2d");
  if (!octx) return null;

  drawBackground(octx, w, h, bg, bgTimeMs ?? now);

  let dx: number, dy: number, dw: number, dh: number, r: number;
  if (layout) {
    dx = layout.screen[0] * w;
    dy = layout.screen[1] * h;
    dw = layout.screen[2] * w;
    dh = layout.screen[3] * h;
    r = layout.radius * w;
  } else {
    const pad = Math.min(w, h) * 0.045;
    dx = pad;
    dy = pad;
    dw = w - 2 * pad;
    dh = h - 2 * pad;
    r = Math.min(dw, dh) * 0.018 + 6;
  }

  const screenAlpha = layout?.screenAlpha ?? 1;
  const src = layout?.src ?? FULL_SRC;
  drawScreenPanel(
    octx,
    layer,
    { dx, dy, dw, dh, r, w, h, alpha: screenAlpha, src },
    screen,
    mix,
    light.window,
  );
  const [vw, vh] = frameSize(screen);

  const scale = Math.max(cam.scale, 0.01);
  const cw = Math.max(1, w / scale),
    ch = Math.max(1, h / scale);
  const camPxX = dx + cam.cx * dw,
    camPxY = dy + cam.cy * dh;
  const cx0 = Math.min(Math.max(camPxX - cw / 2, 0), Math.max(0, w - cw));
  const cy0 = Math.min(Math.max(camPxY - ch / 2, 0), Math.max(0, h - ch));
  ctx.drawImage(offscreen, cx0, cy0, cw, ch, 0, 0, w, h);

  const pip = layout?.cam;
  const camAlpha = layout?.camAlpha ?? 1;
  if (pip && webcam && webcam.videoWidth > 0 && webcam.videoHeight > 0 && camAlpha > 0.004) {
    paintPanel(ctx, camAlpha, layer, w, h, (c) => {
      const [x, y, pw, ph] = [pip[0] * w, pip[1] * h, pip[2] * w, pip[3] * h];
      const r = pip[4] * w;
      c.save();
      roundRect(c, x, y, pw, ph, r);
      c.clip();
      c.filter = bright(light.camera);
      coverDraw(c, webcam, webcam.videoWidth, webcam.videoHeight, x, y, pw, ph);
      c.restore();
      drawRing(c, x, y, pw, ph, r, pip[5] * w, [pip[6], pip[7], pip[8]]);
    });
  }
  return {
    panel: [dx, dy, dw, dh],
    crop: [cx0, cy0, cw, ch],
    src,
    screenAlpha,
    hasVideo: vw > 0 && vh > 0,
  };
}
