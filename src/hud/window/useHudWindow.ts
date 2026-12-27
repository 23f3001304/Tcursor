import { useEffect, useRef } from "react";
import { useMotionValue, type MotionValue } from "motion/react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { morph, resizeWindow } from "./morph";

// Keeps the window around the glass, and says how high the glass is at this moment.
export function useHudWindow(height: number): MotionValue<number> {
  const win = getCurrentWindow();
  const glass = useMotionValue(height);
  const shown = useRef<number | null>(null);

  useEffect(() => {
    const first = shown.current === null;
    shown.current = height;
    if (first) void resizeWindow(height).then(() => win.center());
    else void morph(glass, height);
  }, [height]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void win
      .onScaleChanged(() => void resizeWindow(Math.max(glass.get(), shown.current ?? 0)))
      .then((un) => (gone ? un() : (stop = un)));
    return () => {
      gone = true;
      stop?.();
    };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  return glass;
}
