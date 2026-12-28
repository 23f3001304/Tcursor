import charts from "../../../src-tauri/src/edit/art/ready/graphics/charts.json";
import diagrams from "../../../src-tauri/src/edit/art/ready/graphics/diagrams.json";
import essay from "../../../src-tauri/src/edit/art/ready/graphics/essay.json";
import figures from "../../../src-tauri/src/edit/art/ready/graphics/figures.json";
import film from "../../../src-tauri/src/edit/art/ready/graphics/film.json";
import faces from "../../../src-tauri/src/edit/art/ready/graphics/interface.json";
import numbers from "../../../src-tauri/src/edit/art/ready/graphics/numbers.json";
import solids from "../../../src-tauri/src/edit/art/ready/graphics/solids.json";
import styles from "../../../src-tauri/src/edit/art/ready/styles/styles.json";
import type { Art } from "./types";

// The look that shows a drawing.
export const GRAPHIC = "graphic";

export interface ReadyGraphic {
  key: string;
  name: string;
  group: "numbers" | "charts" | "diagrams" | "figures" | "interface" | "film" | "essay" | "solids";
  say: string;
  secs: number;
  art: Partial<Art>;
}

export interface GraphicStyle {
  key: string;
  name: string;
  say: string;
  font: string;
  tones: Record<string, string>;
}

export const GRAPHICS = [
  ...numbers,
  ...charts,
  ...diagrams,
  ...figures,
  ...faces,
  ...film,
  ...essay,
  ...solids,
] as unknown as readonly ReadyGraphic[];
export const STYLES = styles as unknown as readonly GraphicStyle[];

export const GRAPHIC_GROUPS = [
  { key: "numbers", name: "Numbers" },
  { key: "charts", name: "Charts" },
  { key: "diagrams", name: "Diagrams" },
  { key: "figures", name: "Figures" },
  { key: "interface", name: "Interface" },
  { key: "film", name: "Film" },
  { key: "essay", name: "Essay" },
  { key: "solids", name: "3D" },
] as const;

export const graphicOf = (key: string): ReadyGraphic | undefined => GRAPHICS.find((g) => g.key === key);

// The names under which the engine draws a picture of one (`look_stills`).
export const graphicStill = (key: string, style?: string | null): string =>
  [GRAPHIC, key, style].filter(Boolean).join("/");
export const assetStill = (id: string): string => `asset/${id}`;
