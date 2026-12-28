import type { ReactNode } from "react";
import type { LookGroup } from "../../../shared/looks/catalog";
import { GROUP_MARKS } from "./groupShapes";

export type Mark =
  | "background"
  | "cursor"
  | "camera"
  | "captions"
  | "effects"
  | "sound"
  | "music"
  | "zoom"
  | "recording"
  | "layout"
  | "text"
  | "blur"
  | "pixelate"
  | "highlight"
  | "spotlight"
  | "cut"
  | "speed"
  | "graphics"
  | LookGroup;

export type Hue = "ink" | "green" | "amber" | "pink" | "cyan" | "blue" | "teal";

export const HUE_OF: Record<Mark, Hue> = {
  background: "ink",
  cursor: "ink",
  recording: "ink",
  cut: "ink",
  camera: "green",
  layout: "green",
  captions: "amber",
  effects: "pink",
  text: "pink",
  blur: "pink",
  pixelate: "pink",
  highlight: "pink",
  spotlight: "pink",
  sound: "cyan",
  music: "cyan",
  zoom: "blue",
  speed: "teal",
  graphics: "teal",
  depth: "pink",
  clicks: "pink",
  movement: "pink",
  light: "pink",
  "point-out": "pink",
  words: "pink",
  business: "pink",
  own: "pink",
};

const BARS = [
  [3.2, 6],
  [7.2, 12],
  [11.2, 17],
  [15.2, 10],
  [19.2, 5],
] as const;
const CELLS = [
  [3, 3, 1],
  [9.4, 3, 0.4],
  [15.8, 3, 0.75],
  [3, 9.4, 0.5],
  [9.4, 9.4, 1],
  [15.8, 9.4, 0.35],
  [3, 15.8, 0.8],
  [9.4, 15.8, 0.35],
  [15.8, 15.8, 1],
] as const;
const PLATE = <rect x="1.8" y="3.4" width="20.4" height="17.2" rx="4.6" opacity=".34" />;

export const SHAPES: Record<Mark, ReactNode> = {
  ...GROUP_MARKS,
  background: (
    <g className="g-win">
      <rect x="3.6" y="5.4" width="16.8" height="13.2" rx="3" />
      <circle cx="6.8" cy="8.5" r=".9" className="g-cut" />
      <circle cx="9.5" cy="8.5" r=".9" className="g-cut" />
      <rect x="6" y="11.4" width="12" height="4.6" rx="1.3" className="g-cut soft" />
    </g>
  ),
  cursor: (
    <>
      <circle className="g-ring" cx="8" cy="7" r="5.6" fill="none" strokeWidth="1.6" />
      <path
        className="g-arrow"
        d="M7.2 5.4 18.4 12.4 12.9 13.7 9.8 18.6Z"
        strokeWidth="2"
        strokeLinejoin="round"
      />
    </>
  ),
  camera: (
    <>
      <circle cx="12" cy="12" r="9.4" opacity=".42" />
      <g className="g-head">
        <circle cx="12" cy="9.9" r="3.3" />
        <path d="M5.9 18.1a6.6 6.6 0 0 1 12.2 0 9 9 0 0 1-12.2 0Z" />
      </g>
    </>
  ),
  captions: (
    <>
      <rect x="2" y="4.2" width="20" height="15.6" rx="4.8" opacity=".42" />
      <g className="g-say">
        <rect x="6" y="9" width="6.4" height="2.3" rx="1.15" />
        <rect x="13.8" y="9" width="4.2" height="2.3" rx="1.15" />
        <rect x="6" y="13" width="3.6" height="2.3" rx="1.15" />
        <rect x="11" y="13" width="7" height="2.3" rx="1.15" />
      </g>
    </>
  ),
  effects: (
    <>
      <circle cx="9" cy="12" r="6.4" />
      <circle cx="15" cy="12" r="6.4" opacity=".46" />
    </>
  ),
  sound: (
    <g className="g-bars">
      {BARS.map(([x, h]) => (
        <rect key={x} x={x - 0.4} y={12 - h / 2} width="2.6" height={h} rx="1.3" />
      ))}
    </g>
  ),
  music: <path d="M9.4 6.4 20.4 3.8v11.4a3.8 3.2 0 1 1-2.2-2.9V8.6l-6.6 1.6v7.2a3.8 3.2 0 1 1-2.2-2.9Z" />,
  zoom: (
    <>
      <circle cx="10.6" cy="10.6" r="6.6" opacity=".34" />
      <circle cx="10.6" cy="10.6" r="5.6" fill="none" strokeWidth="2.2" />
      <path d="m15.2 15.2 4.4 4.4" strokeWidth="2.6" strokeLinecap="round" />
    </>
  ),
  recording: (
    <>
      <rect x="2.8" y="5" width="18.4" height="14" rx="3.6" opacity=".34" />
      <path d="M10 9.2 15 12l-5 2.8Z" strokeWidth="1.8" strokeLinejoin="round" />
    </>
  ),
  layout: (
    <>
      <rect x="1.8" y="4.2" width="20.4" height="15.6" rx="4.4" opacity=".36" />
      <rect x="5" y="7.4" width="8.6" height="9.2" rx="2" />
      <circle cx="17.3" cy="14" r="2.6" />
    </>
  ),
  text: (
    <>
      <rect x="2" y="3.4" width="20" height="17.2" rx="4.8" opacity=".36" />
      <path d="M7.4 8.2h9.2M12 8.2v8.2" fill="none" strokeWidth="2.5" strokeLinecap="round" />
    </>
  ),
  blur: (
    <>
      <circle cx="12" cy="12" r="9.6" opacity=".26" />
      <circle cx="12" cy="12" r="6.6" opacity=".42" />
      <circle cx="12" cy="12" r="3.5" />
    </>
  ),
  pixelate: (
    <>
      {CELLS.map(([x, y, o]) => (
        <rect key={`${x}-${y}`} x={x} y={y} width="5.2" height="5.2" rx="1.2" opacity={o} />
      ))}
    </>
  ),
  highlight: (
    <>
      {PLATE}
      <rect x="6" y="8.4" width="12" height="7.2" rx="2" />
    </>
  ),
  spotlight: (
    <>
      {PLATE}
      <circle cx="12" cy="12" r="5.2" />
    </>
  ),
  cut: (
    <>
      <circle cx="6.6" cy="17" r="2.9" fill="none" strokeWidth="2.1" />
      <circle cx="17.4" cy="17" r="2.9" fill="none" strokeWidth="2.1" />
      <path d="M8.2 14.6 15.8 4.4M15.8 14.6 8.2 4.4" fill="none" strokeWidth="2.2" strokeLinecap="round" />
    </>
  ),
  speed: (
    <>
      <path d="M3.6 6.6 11 12l-7.4 5.4Z" strokeWidth="2" strokeLinejoin="round" opacity=".55" />
      <path d="M12.4 6.6 19.8 12l-7.4 5.4Z" strokeWidth="2" strokeLinejoin="round" />
    </>
  ),
};
