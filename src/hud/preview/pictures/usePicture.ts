import { useEffect, useState } from "react";
import { targetThumbnail } from "../../../shared/ipc/targets";

const AFTER_MISS_MS = 8000;

let line: Promise<unknown> = Promise.resolve();

function ask(id: string, maxW: number, still: () => boolean): Promise<string | null> {
  const next = line.then(() => (still() ? targetThumbnail(id, maxW) : null)).catch(() => null);
  line = next;
  return next;
}

// A still of a screen or a window, taken again after `everyMs`, or only once.
export function usePicture(id: string | null, maxW: number, everyMs: number | null): string | null {
  const [shot, setShot] = useState<{ id: string; url: string } | null>(null);
  useEffect(() => {
    if (!id) return;
    let here = true;
    let timer = 0;
    const look = async () => {
      const url = document.hidden ? null : await ask(id, maxW, () => here);
      if (!here) return;
      if (url) setShot({ id, url });
      if (everyMs) timer = window.setTimeout(look, url || document.hidden ? everyMs : AFTER_MISS_MS);
    };
    void look();
    return () => {
      here = false;
      clearTimeout(timer);
    };
  }, [id, maxW, everyMs]);
  return shot && shot.id === id ? shot.url : null;
}
