import {
  availableMonitors,
  currentMonitor,
  getCurrentWindow,
  LogicalSize,
  PhysicalPosition,
  PhysicalSize,
  type Monitor,
} from "@tauri-apps/api/window";
import {
  fills,
  keepPlace,
  LEAST,
  openingRect,
  readPlace,
  screenOf,
  toggled,
  type Rect,
  type Screen,
} from "./windowPlace";

const SETTLED_MS = 300;

const screenFrom = (m: Monitor): Screen => ({
  x: m.workArea.position.x,
  y: m.workArea.position.y,
  w: m.workArea.size.width,
  h: m.workArea.size.height,
  scale: m.scaleFactor,
});

async function screens(): Promise<{ all: Screen[]; here: Screen }> {
  const all = (await availableMonitors()).map(screenFrom);
  const now = await currentMonitor();
  const here = now ? screenFrom(now) : all[0];
  if (!here) throw new Error("no screen");
  return { all, here };
}

async function rectNow(): Promise<Rect> {
  const win = getCurrentWindow();
  const [p, s] = await Promise.all([win.outerPosition(), win.outerSize()]);
  return { x: p.x, y: p.y, w: s.width, h: s.height };
}

async function moveTo(r: Rect): Promise<void> {
  const win = getCurrentWindow();
  await win.setPosition(new PhysicalPosition(r.x, r.y));
  await win.setSize(new PhysicalSize(r.w, r.h));
}

export async function openEditorWindow(): Promise<void> {
  const win = getCurrentWindow();
  await win.setResizable(true);
  await win.setAlwaysOnTop(false);
  await win.setMinSize(new LogicalSize(LEAST.w, LEAST.h));
  const { all, here } = await screens();
  await moveTo(openingRect(readPlace(), all, here));
}

export async function toggleFull(): Promise<void> {
  const [now, { all, here }] = await Promise.all([rectNow(), screens()]);
  await moveTo(toggled(now, readPlace(), screenOf(now, all, here)));
}

export function watchWindow(onFull: (full: boolean) => void): () => void {
  const win = getCurrentWindow();
  let timer = 0;
  let live = true;
  const look = async () => {
    const [now, { all, here }, small] = await Promise.all([rectNow(), screens(), win.isMinimized()]);
    if (!live || small) return;
    const s = screenOf(now, all, here);
    keepPlace(now, s);
    onFull(fills(now, s));
  };
  const soon = () => {
    clearTimeout(timer);
    timer = window.setTimeout(() => void look().catch(() => {}), SETTLED_MS);
  };
  const offs = [win.onResized(soon), win.onMoved(soon)];
  soon();
  return () => {
    live = false;
    clearTimeout(timer);
    offs.forEach((o) => void o.then((off) => off()).catch(() => {}));
  };
}
