import type { ClickSample } from "../../../shared/ipc";
import { drawCursorSprite, type DrawCursor } from "../cursor/cursorPreview";
import { panelFactor, panelClipRect, contentScale } from "../cursor/cursorPanel";
import type { DrawCam, PreviewGeom } from "./previewCanvas";

const GONE_ALPHA = 0.01;

export function drawCursorLayer(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  cam: DrawCam,
  cursor: DrawCursor | null,
  clicks: ClickSample[],
  clock: [number, number],
  insetW: number,
  g: PreviewGeom,
) {
  if (!cursor || !g.hasVideo || g.screenAlpha <= GONE_ALPHA) return;
  const [dx, dy, dw, dh] = g.panel;
  const [cx0, cy0, cw, ch] = g.crop;
  const pos: [number, number] = [
    ((dx + cam.curx * dw - cx0) * w) / cw,
    ((dy + cam.cury * dh - cy0) * h) / ch,
  ];
  const panel = panelFactor(dw / w, insetW);
  const place = {
    pos,
    panel,
    clip: panelClipRect({ x: dx, y: dy, w: dw, h: dh }, { cx0, cy0, cw, ch }, w, h),
    alpha: Math.min(1, g.screenAlpha),
    capturedScale: contentScale(panel, insetW * w, (cursor.captured?.srcW ?? 0) * g.src[2]),
  };
  drawCursorSprite(ctx, place, clock, cursor, clicks, h);
}
