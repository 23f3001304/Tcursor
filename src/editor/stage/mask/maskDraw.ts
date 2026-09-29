import { roundRect } from "../canvas/previewDraw";
import type { MaskPx } from "./maskPreview";

export function drawMasks(ctx: CanvasRenderingContext2D, c: HTMLCanvasElement, masks: MaskPx[]) {
  for (const m of masks) {
    if (m.alpha > 0 && m.kind === 3) highlight(ctx, c, m);
  }
}

function highlight(ctx: CanvasRenderingContext2D, c: HTMLCanvasElement, m: MaskPx) {
  const [w, h] = [m.mx[0] - m.mn[0], m.mx[1] - m.mn[1]];
  ctx.save();
  roundRect(ctx, m.mn[0], m.mn[1], w, h, m.r);
  ctx.rect(0, 0, c.width, c.height);
  ctx.fillStyle = `rgba(0, 0, 0, ${(m.dim * m.alpha).toFixed(3)})`;
  ctx.fill("evenodd");
  ctx.restore();
}
