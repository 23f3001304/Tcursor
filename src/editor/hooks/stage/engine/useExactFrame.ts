import { useEffect, useRef, type RefObject } from "react";
import { previewFrame } from "../../../../shared/ipc";
import { frameOf, msOf } from "../../../stage/reel/frames";

export interface ExactFrame {
  key: string;
  img: HTMLImageElement;
}

export const SETTLE_MS = 160;

export function exactKey(outMs: number, editGen: number): string {
  return `${frameOf(outMs)}|${editGen}`;
}

export function wantsExact(
  playing: boolean,
  draft: boolean,
  folder: string,
  key: string,
  held: ExactFrame | null,
): boolean {
  return !playing && !draft && folder !== "" && held?.key !== key;
}

function picture(url: string): Promise<HTMLImageElement> {
  return new Promise((done, fail) => {
    const img = new Image();
    img.onload = () => done(img);
    img.onerror = () => fail(new Error("the picture did not open"));
    img.src = url;
  });
}

export function useExactFrame(a: {
  folder: string;
  playing: boolean;
  outMs: number;
  draft: boolean;
  // Only the engine can draw what is on now, so there is nothing to show while waiting.
  eager: boolean;
  editGen: number;
  dirtyRef: RefObject<boolean>;
}): RefObject<ExactFrame | null> {
  const { folder, playing, outMs, draft, eager, editGen, dirtyRef } = a;
  const exactRef = useRef<ExactFrame | null>(null);
  const want = useRef<{ key: string; outMs: number } | null>(null);
  const busy = useRef(false);
  const key = exactKey(outMs, editGen);

  useEffect(() => {
    exactRef.current = null;
    return () => {
      want.current = null;
    };
  }, [folder]);

  useEffect(() => {
    // One request at a time: the next one asks for wherever the playhead is by then.
    const fetchAll = async () => {
      if (busy.current) return;
      busy.current = true;
      while (want.current && want.current.key !== exactRef.current?.key) {
        const asked = want.current;
        try {
          const img = await picture(await previewFrame(folder, asked.outMs));
          if (!want.current) break;
          exactRef.current = { key: asked.key, img };
          dirtyRef.current = true;
        } catch {
          if (want.current === asked) want.current = null;
        }
      }
      busy.current = false;
    };
    if (!wantsExact(playing, draft, folder, key, exactRef.current)) {
      want.current = null;
      return;
    }
    const ask = () => {
      want.current = { key, outMs: msOf(frameOf(outMs)) };
      void fetchAll();
    };
    if (eager) return ask();
    const timer = setTimeout(ask, SETTLE_MS);
    return () => clearTimeout(timer);
  }, [folder, playing, key, draft, eager]); // eslint-disable-line react-hooks/exhaustive-deps

  return exactRef;
}
