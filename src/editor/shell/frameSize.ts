import { useCallback, useMemo, useState, type CSSProperties, type PointerEvent } from "react";

const KEY = "tcursor.editor.frame";
const SIDE = { min: 340, max: 560, keepForPicture: 520 };
const TRACKS = { min: 140, keepAbove: 466 };

export interface FrameSize {
  side?: number;
  tracks?: number;
}

export const clampSide = (px: number, winW: number): number =>
  Math.round(Math.max(SIDE.min, Math.min(SIDE.max, winW - SIDE.keepForPicture, px)));
export const clampTracks = (px: number, winH: number): number =>
  Math.round(Math.max(TRACKS.min, Math.min(winH - TRACKS.keepAbove, px)));

export function readFrame(): FrameSize {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "{}") as FrameSize;
    const num = (n: unknown) => (typeof n === "number" && Number.isFinite(n) ? n : undefined);
    return { side: num(v.side), tracks: num(v.tracks) };
  } catch {
    return {};
  }
}

function writeFrame(f: FrameSize): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(f));
  } catch {}
}

const frameVars = (f: FrameSize) =>
  ({
    ...(f.side ? { "--e-side-set": `${f.side}px` } : {}),
    ...(f.tracks ? { "--e-tracks-set": `${f.tracks}px` } : {}),
  }) as CSSProperties;

export function useFrameSize() {
  const [size, setSize] = useState(readFrame);
  const save = useCallback((part: FrameSize) => {
    setSize((s) => {
      const next = { ...s, ...part };
      writeFrame(next);
      return next;
    });
  }, []);

  const drag = useCallback(
    (e: PointerEvent<HTMLElement>, name: keyof FrameSize, at: (q: globalThis.PointerEvent) => number) => {
      const grip = e.currentTarget;
      const root = grip.closest<HTMLElement>(".editor");
      if (e.button !== 0 || !root) return;
      let last: number | null = null;
      grip.setPointerCapture(e.pointerId);
      const move = (q: globalThis.PointerEvent) => {
        last = at(q);
        root.style.setProperty(`--e-${name}-set`, `${last}px`);
      };
      grip.addEventListener("pointermove", move);
      grip.addEventListener(
        "lostpointercapture",
        () => {
          grip.removeEventListener("pointermove", move);
          if (last !== null) save({ [name]: last });
        },
        { once: true },
      );
    },
    [save],
  );

  const sideGrip = useMemo(
    () => ({
      onPointerDown: (e: PointerEvent<HTMLElement>) => {
        const off =
          e.currentTarget.closest<HTMLElement>(".e-side")!.getBoundingClientRect().right - e.clientX;
        drag(e, "side", (q) => clampSide(q.clientX + off - 8, window.innerWidth));
      },
      onDoubleClick: () => save({ side: undefined }),
    }),
    [drag, save],
  );
  const tracksGrip = useMemo(
    () => ({
      onPointerDown: (e: PointerEvent<HTMLElement>) => {
        const h = e.currentTarget.parentElement!.querySelector<HTMLElement>(".e-tracks")!.offsetHeight;
        const y = e.clientY;
        drag(e, "tracks", (q) => clampTracks(h + y - q.clientY, window.innerHeight));
      },
      onDoubleClick: () => save({ tracks: undefined }),
    }),
    [drag, save],
  );
  return { vars: frameVars(size), sideGrip, tracksGrip };
}
