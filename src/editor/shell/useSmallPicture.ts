import { useEffect, useState } from "react";

const WIDTH = 240;

export function useSmallPicture(url: string): string {
  const [small, setSmall] = useState("");
  useEffect(() => {
    if (!url) return;
    let live = true;
    const img = new Image();
    img.onload = () => {
      if (!live || !img.naturalWidth) return;
      const c = document.createElement("canvas");
      c.width = WIDTH;
      c.height = Math.max(1, Math.round((WIDTH * img.naturalHeight) / img.naturalWidth));
      const ctx = c.getContext("2d");
      if (!ctx) return;
      ctx.imageSmoothingQuality = "high";
      ctx.drawImage(img, 0, 0, c.width, c.height);
      setSmall(c.toDataURL("image/jpeg", 0.86));
    };
    img.src = url;
    return () => {
      live = false;
    };
  }, [url]);
  return small;
}
