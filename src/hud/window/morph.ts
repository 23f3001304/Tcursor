import { animate, type MotionValue } from "motion/react";
import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { setCapturable } from "../../shared/ipc";
import { CARD } from "./hudSize";

export const GLIDE = { duration: 0.36, ease: [0.32, 0.72, 0, 1] as const };

const reduce = () =>
  typeof matchMedia !== "undefined" && matchMedia("(prefers-reduced-motion: reduce)").matches;

let latest = 0;

export interface Span {
  at: number;
  size: number;
}

export function inside(want: Span, area: Span): number {
  return Math.max(area.at, Math.min(area.at + area.size - want.size, want.at));
}

export const keepHidden = (): Promise<void> =>
  setCapturable(false).then(
    () => undefined,
    () => undefined,
  );

export const resizeWindow = (height: number): Promise<void> =>
  getCurrentWindow()
    .setSize(new LogicalSize(CARD.w, height))
    .then(keepHidden, () => undefined);

type Move = (share: number) => void;

// How far the window has to move so that it does not run off the screen at its new height.
async function wayIn(height: number): Promise<Move | null> {
  const win = getCurrentWindow();
  const [at, scale, monitor] = await Promise.all([win.outerPosition(), win.scaleFactor(), currentMonitor()]);
  if (!monitor) return null;
  const { position, size } = monitor.workArea;
  const x = inside({ at: at.x, size: CARD.w * scale }, { at: position.x, size: size.width });
  const y = inside({ at: at.y, size: height * scale }, { at: position.y, size: size.height });
  if (x === at.x && y === at.y) return null;
  const mix = (from: number, to: number, share: number) => Math.round(from + (to - from) * share);
  let last = at;
  return (share) => {
    const next = new PhysicalPosition(mix(at.x, x, share), mix(at.y, y, share));
    if (next.x === last.x && next.y === last.y) return;
    last = next;
    void win.setPosition(next);
  };
}

// Changes the height of the glass. The window itself is only ever cut or enlarged where it is
// transparent: before the glass grows, and after it has shrunk.
export async function morph(glass: MotionValue<number>, to: number): Promise<void> {
  const run = ++latest;
  glass.stop();
  const from = glass.get();
  let move: Move | null = null;
  if (to > from) {
    [move] = await Promise.all([wayIn(to).catch(() => null), resizeWindow(to)]);
    if (run !== latest) return;
  }
  const glide = reduce() ? { duration: 0 } : GLIDE;
  const onUpdate = (h: number) => move?.((h - from) / (to - from));
  await animate(glass, to, { ...glide, onUpdate });
  if (run === latest && to < from) await resizeWindow(to);
}
