import { useEffect, useState, type CSSProperties } from "react";
import { alphaBounds, fitBox, type Box } from "../glyphFit";

interface Drawn {
  src: string;
  box: Box;
  w: number;
  h: number;
}

function measure(img: HTMLImageElement): Drawn | null {
  const canvas = document.createElement("canvas");
  canvas.width = img.naturalWidth;
  canvas.height = img.naturalHeight;
  const ctx = canvas.getContext("2d");
  if (!ctx || !canvas.width || !canvas.height) return null;
  try {
    ctx.drawImage(img, 0, 0);
    const { width: w, height: h } = canvas;
    const box = alphaBounds(ctx.getImageData(0, 0, w, h).data, w, h);
    return box && { src: img.src, box, w, h };
  } catch {
    return null;
  }
}

export function useGlyphFit(src: string, plate: number, fitW: number, fitH: number): CSSProperties {
  const [drawn, setDrawn] = useState<Drawn | null>(null);
  useEffect(() => {
    setDrawn(null);
    if (!src) return;
    let live = true;
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => live && setDrawn(measure(img));
    img.src = src;
    return () => {
      live = false;
    };
  }, [src]);
  if (!drawn) return { position: "absolute", inset: 0, width: "100%", height: "100%", objectFit: "contain" };
  return { position: "absolute", ...fitBox(drawn.box, drawn.w, drawn.h, fitW, fitH, plate, plate) };
}
