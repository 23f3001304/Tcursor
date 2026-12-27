import type { ReactNode } from "react";
import { GROUPS, type LookGroup } from "../../../shared/looks/catalog";

export interface GroupShape {
  soft: string;
  solid: string;
}

const bar = (x: number, y: number, w: number, h: number, r: number): string =>
  `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}Z`;
const dot = (x: number, y: number, r: number): string =>
  `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;

const RAYS = [0, 45, 90, 135, 180, 225, 270, 315]
  .map((deg) => {
    const [x, y] = [Math.cos((deg * Math.PI) / 180), Math.sin((deg * Math.PI) / 180)];
    return dot(+(12 + x * 8.6).toFixed(2), +(12 + y * 8.6).toFixed(2), 1.6);
  })
  .join("");

// The groups of effects, and the graphics.
export type Shaped = LookGroup | "graphics";

// Drawn twice: as SVG in the panels and with Path2D on the timeline.
export const GROUP_SHAPES: Record<Shaped, GroupShape> = {
  depth: { soft: bar(7.4, 3, 14.6, 11.4, 3), solid: bar(2, 8.6, 14.6, 11.4, 3) },
  clicks: { soft: dot(9.4, 9.4, 7.4), solid: "M8.6 8.2 21.4 13.2 15.8 15.4 13.4 21Z" },
  movement: { soft: bar(2, 4.6, 8.6, 14.8, 2.8), solid: bar(13.4, 4.6, 8.6, 14.8, 2.8) },
  light: { soft: RAYS, solid: dot(12, 12, 4.8) },
  "point-out": {
    soft: bar(8, 8, 8, 8, 2.4),
    solid:
      "M2.4 9V6.4a4 4 0 0 1 4-4H9v2.6H6.4A1.4 1.4 0 0 0 5 6.4V9Z" +
      "M15 2.4h2.6a4 4 0 0 1 4 4V9H19V6.4A1.4 1.4 0 0 0 17.6 5H15Z" +
      "M21.6 15v2.6a4 4 0 0 1-4 4H15V19h2.6a1.4 1.4 0 0 0 1.4-1.4V15Z" +
      "M9 21.6H6.4a4 4 0 0 1-4-4V15H5v2.6A1.4 1.4 0 0 0 6.4 19H9Z",
  },
  words: {
    soft: bar(2.4, 17.4, 19.2, 3.2, 1.6),
    solid: "M10.4 3h3.2l4.8 11.6h-3.2l-.9-2.4H9.7l-.9 2.4H5.6ZM12 6.3l-1.4 3.6h2.8Z",
  },
  business: {
    soft: bar(2.6, 12.4, 5, 8.2, 1.8) + bar(9.5, 8, 5, 12.6, 1.8),
    solid: bar(16.4, 3.4, 5, 17.2, 1.8),
  },
  own: {
    soft: bar(2, 6.3, 20, 3.4, 1.7) + bar(2, 14.3, 20, 3.4, 1.7),
    solid: dot(8.2, 8, 3.8) + dot(15.8, 16, 3.8),
  },
  graphics: {
    soft: "M10.6 4.8v8.6h8.6a8.6 8.6 0 1 1-8.6-8.6Z",
    solid:
      "M13.4 3.4a1.2 1.2 0 0 1 1.4-1.2 8.6 8.6 0 0 1 7 7 1.2 1.2 0 0 1-1.2 1.4h-6a1.2 1.2 0 0 1-1.2-1.2Z",
  },
};

export const GROUP_MARKS = Object.fromEntries(
  [...GROUPS.map((g): Shaped => g.key), "graphics" as const].map((key) => [
    key,
    <>
      <path d={GROUP_SHAPES[key].soft} opacity=".4" />
      <path d={GROUP_SHAPES[key].solid} fillRule="evenodd" />
    </>,
  ]),
) as Record<Shaped, ReactNode>;
