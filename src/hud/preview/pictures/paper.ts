import { useEffect, useState } from "react";
import { backgroundThumbs } from "../../../shared/ipc";
import type { BackgroundSettings } from "../../settings/settings";

type Rgb = [number, number, number];

const KEY = "tcursor.hud.paper";
const CLASSIC: Rgb[] = [
  [36, 41, 56],
  [88, 64, 111],
];

const COOL: Rgb[] = [
  [22, 40, 78],
  [46, 96, 164],
  [92, 168, 200],
];

export function gradientPicture(stops: Rgb[], deg: number): string {
  const a = (deg * Math.PI) / 180;
  const [dx, dy] = [Math.sin(a) / 2, -Math.cos(a) / 2];
  const marks = stops
    .map((c, i) => `<stop offset='${i / Math.max(1, stops.length - 1)}' stop-color='rgb(${c.join(",")})'/>`)
    .join("");
  const line = `x1='${0.5 - dx}' y1='${0.5 - dy}' x2='${0.5 + dx}' y2='${0.5 + dy}'`;
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='160' height='90'><linearGradient id='g' ${line}>${marks}</linearGradient><rect width='160' height='90' fill='url(#g)'/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg).replace(/'/g, "%27")}`;
}

export const PLAIN = gradientPicture(CLASSIC, 135);
export const LIGHT = gradientPicture(COOL, 150);

export const lightOf = (paper: string): string => (paper === PLAIN ? LIGHT : paper);

export function drawnPaper(bg: BackgroundSettings): string | null {
  if (bg.kind === "solid") return gradientPicture([bg.solid, bg.solid], 135);
  if (bg.kind === "gradient") {
    const mid = bg.gradient_mid ? [bg.gradient_mid] : [];
    return gradientPicture([bg.gradient_from, ...mid, bg.gradient_to], bg.gradient_angle_deg);
  }
  return bg.kind === "mesh" && bg.mesh ? null : PLAIN;
}

const SOFT = { w: 320, h: 180, blur: 3 };

async function soften(url: string): Promise<string> {
  const img = new Image();
  img.src = url;
  await img.decode();
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [SOFT.w, SOFT.h];
  const ctx = canvas.getContext("2d");
  if (!ctx) return url;
  const over = SOFT.blur * 3;
  ctx.imageSmoothingQuality = "high";
  ctx.filter = `blur(${SOFT.blur}px)`;
  ctx.drawImage(img, -over, -over, SOFT.w + over * 2, SOFT.h + over * 2);
  return canvas.toDataURL("image/jpeg", 0.9);
}

interface Kept {
  id: string;
  url: string;
}

function kept(): Kept | null {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "null") as Kept | null;
  } catch {
    return null;
  }
}

function keep(paper: Kept): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(paper));
  } catch {}
}

export function usePaper(bg: BackgroundSettings | undefined): string {
  const [url, setUrl] = useState(() => kept()?.url ?? "");
  useEffect(() => {
    if (!bg) return;
    let live = true;
    const show = (paper: Kept) => {
      if (!live) return;
      setUrl(paper.url);
      keep(paper);
    };
    const drawn = drawnPaper(bg);
    const last = kept();
    if (drawn) show({ id: "", url: drawn });
    else if (last?.id === bg.mesh) setUrl(last.url);
    else
      backgroundThumbs()
        .then((all) => all.find((t) => t.id === bg.mesh))
        .then((t) => (t ? soften(`data:image/png;base64,${t.png_base64}`) : PLAIN))
        .then((url) => show({ id: bg.mesh, url }))
        .catch(() => {});
    return () => {
      live = false;
    };
  }, [bg]);
  return url;
}
