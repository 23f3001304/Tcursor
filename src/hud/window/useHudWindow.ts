import { useEffect, useRef } from "react";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { hudSize, type HudMode, type PillParts, type SheetSize } from "./hudSize";
import { keepHidden, morphWindow } from "./morph";

const GLIDE_MS = 220;

export function useHudWindow(mode: HudMode, pill: PillParts, sheet: SheetSize) {
  const win = getCurrentWindow();
  const wanted = hudSize(mode, pill, sheet);
  const want = useRef(wanted);
  const shown = useRef<typeof wanted | null>(null);
  want.current = wanted;

  useEffect(() => {
    const from = shown.current;
    const { width, height } = want.current;
    shown.current = { width, height };
    if (from) {
      if (from.width !== width || from.height !== height) void morphWindow(width, height, GLIDE_MS);
      return;
    }
    void (async () => {
      await win.setSize(new LogicalSize(width, height));
      await win.center();
      await keepHidden();
    })();
  }, [wanted.width, wanted.height]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void win
      .onScaleChanged(() => {
        const { width, height } = want.current;
        void win.setSize(new LogicalSize(width, height)).then(keepHidden);
      })
      .then((un) => (gone ? un() : (stop = un)));
    return () => {
      gone = true;
      stop?.();
    };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
}
