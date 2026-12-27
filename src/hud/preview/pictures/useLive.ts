import { useEffect, useRef, useState, type RefObject } from "react";
import { watch } from "./watch";

function useVisible(): boolean {
  const [visible, setVisible] = useState(!document.hidden);
  useEffect(() => {
    const look = () => setVisible(!document.hidden);
    document.addEventListener("visibilitychange", look);
    return () => document.removeEventListener("visibilitychange", look);
  }, []);
  return visible;
}

export interface Live {
  ref: RefObject<HTMLCanvasElement | null>;
  // Width by height of what the canvas shows, or null while it shows nothing of this target.
  aspect: number | null;
}

// The live picture of a screen or a window, drawn into a canvas. It rests while the window is hidden.
export function useLive(id: string | null, maxW: number): Live {
  const ref = useRef<HTMLCanvasElement>(null);
  const [shown, setShown] = useState<{ id: string; aspect: number } | null>(null);
  const visible = useVisible();
  useEffect(() => {
    if (!id || !visible) return;
    let live = true;
    const stop = watch(id, maxW, async (jpeg) => {
      if (!jpeg) return setShown(null);
      const picture = await createImageBitmap(jpeg);
      const canvas = ref.current;
      if (live && canvas) {
        const { width, height } = picture;
        if (canvas.width !== width) canvas.width = width;
        if (canvas.height !== height) canvas.height = height;
        canvas.getContext("2d")?.drawImage(picture, 0, 0);
        const aspect = width / height;
        setShown((s) => (s?.id === id && s.aspect === aspect ? s : { id, aspect }));
      }
      picture.close();
    });
    return () => {
      live = false;
      stop();
    };
  }, [id, maxW, visible]);
  return { ref, aspect: shown && shown.id === id ? shown.aspect : null };
}
