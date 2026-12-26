const EDGE = 8;

export interface Placed {
  left: number;
  top: number;
  origin: string;
}

export function placeBox(
  at: { x: number; y: number; up?: boolean },
  box: { w: number; h: number },
  win: { w: number; h: number },
): Placed {
  const left = Math.max(EDGE, Math.min(win.w - box.w - EDGE, at.x));
  const above = at.up || (at.y + box.h > win.h - EDGE && at.y - box.h > EDGE);
  const top = above ? Math.max(EDGE, at.y - box.h) : Math.max(EDGE, Math.min(win.h - box.h - EDGE, at.y));
  return { left, top, origin: `${at.x - left}px ${at.y - top}px` };
}

export function placeBeside(
  row: { left: number; right: number; top: number },
  box: { w: number; h: number },
  win: { w: number; h: number },
): { left: number; top: number } {
  const left = row.right + box.w > win.w - EDGE ? Math.max(EDGE, row.left - box.w) : row.right;
  return { left, top: Math.max(EDGE, Math.min(win.h - box.h - EDGE, row.top)) };
}
