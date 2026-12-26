import { useEffect, useState } from "react";
import { targetThumbnail } from "../../../shared/ipc/targets";

const EVERY_MS = 2000;
const AFTER_MISS_MS = 8000;

let line: Promise<unknown> = Promise.resolve();

function ask(id: string, maxW: number, still: () => boolean): Promise<string | null> {
  const next = line.then(() => (still() ? targetThumbnail(id, maxW) : null)).catch(() => null);
  line = next;
  return next;
}

export function usePicture(id: string | null, maxW: number, live: boolean): string | null {
  const [shot, setShot] = useState<{ id: string; url: string } | null>(null);
  useEffect(() => {
    if (!id) return;
    let here = true;
    let timer = 0;
    const look = async () => {
      const url = document.hidden ? null : await ask(id, maxW, () => here);
      if (!here) return;
      if (url) setShot({ id, url });
      if (live) timer = window.setTimeout(look, url || document.hidden ? EVERY_MS : AFTER_MISS_MS);
    };
    void look();
    return () => {
      here = false;
      clearTimeout(timer);
    };
  }, [id, maxW, live]);
  return shot && shot.id === id ? shot.url : null;
}
