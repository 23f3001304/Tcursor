import { currentMonitor, getCurrentWindow, LogicalSize, PhysicalPosition } from "@tauri-apps/api/window";
import { setCapturable } from "../../shared/ipc";

const reduce = () =>
  typeof matchMedia !== "undefined" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const easeOutCubic = (t: number) => 1 - Math.pow(1 - t, 3);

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

export async function morphWindow(toW: number, toH: number, ms: number): Promise<void> {
  const run = ++latest;
  const win = getCurrentWindow();
  const [at, size, scale, monitor] = await Promise.all([
    win.outerPosition(),
    win.outerSize(),
    win.scaleFactor(),
    currentMonitor().catch(() => null),
  ]);
  if (run !== latest) return;
  const [fromW, fromH] = [size.width / scale, size.height / scale];
  const end = { x: at.x + ((fromW - toW) * scale) / 2, y: at.y };
  const area = monitor?.workArea;
  if (area) {
    end.x = inside({ at: end.x, size: toW * scale }, { at: area.position.x, size: area.size.width });
    end.y = inside({ at: end.y, size: toH * scale }, { at: area.position.y, size: area.size.height });
  }
  const show = (k: number) => {
    const mix = (from: number, to: number) => Math.round(from + (to - from) * k);
    void win.setSize(new LogicalSize(mix(fromW, toW), mix(fromH, toH)));
    return win.setPosition(new PhysicalPosition(mix(at.x, end.x), mix(at.y, end.y)));
  };
  if (reduce() || ms <= 0) await show(1);
  else
    await new Promise<void>((resolve) => {
      let start = 0;
      const step = (now: number) => {
        if (run !== latest) return resolve();
        start ||= now;
        const t = Math.min(1, (now - start) / ms);
        void show(easeOutCubic(t));
        if (t < 1) requestAnimationFrame(step);
        else resolve();
      };
      requestAnimationFrame(step);
    });
  if (run === latest) await keepHidden();
}
