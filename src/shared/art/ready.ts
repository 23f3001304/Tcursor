import charts from "../../../src-tauri/src/edit/art/ready/graphics/charts.json";
import diagrams from "../../../src-tauri/src/edit/art/ready/graphics/diagrams.json";
import editorial from "../../../src-tauri/src/edit/art/ready/graphics/editorial.json";
import essay from "../../../src-tauri/src/edit/art/ready/graphics/essay.json";
import figures from "../../../src-tauri/src/edit/art/ready/graphics/figures.json";
import film from "../../../src-tauri/src/edit/art/ready/graphics/film.json";
import forms from "../../../src-tauri/src/edit/art/ready/graphics/forms.json";
import faces from "../../../src-tauri/src/edit/art/ready/graphics/interface.json";
import numbers from "../../../src-tauri/src/edit/art/ready/graphics/numbers.json";
import solids from "../../../src-tauri/src/edit/art/ready/graphics/solids.json";
import retired from "../../../src-tauri/src/edit/art/ready/graphics/retired.json";
import styles from "../../../src-tauri/src/edit/art/ready/styles/styles.json";
import type { Art } from "./types";

// The look that shows a drawing.
export const GRAPHIC = "graphic";

export interface ReadyGraphic {
  key: string;
  name: string;
  group:
    | "editorial"
    | "numbers"
    | "charts"
    | "diagrams"
    | "figures"
    | "interface"
    | "film"
    | "essay"
    | "solids"
    | "forms";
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

const all = [
  ...editorial,
  ...numbers,
  ...charts,
  ...diagrams,
  ...figures,
  ...faces,
  ...film,
  ...essay,
  ...solids,
  ...forms,
] as unknown as readonly ReadyGraphic[];
// The ones to choose from. A few old ones only live on in the films that have them.
export const GRAPHICS = all.filter((g) => !retired.includes(g.key));
export const STYLES = styles as unknown as readonly GraphicStyle[];

export const GRAPHIC_GROUPS = [
  { key: "editorial", name: "Infographics" },
  { key: "numbers", name: "Numbers" },
  { key: "charts", name: "Charts" },
  { key: "diagrams", name: "Diagrams" },
  { key: "figures", name: "Figures" },
  { key: "interface", name: "Interface" },
  { key: "film", name: "Film" },
  { key: "essay", name: "Essay" },
  { key: "solids", name: "3D" },
  { key: "forms", name: "Forms" },
] as const;

export const graphicOf = (key: string): ReadyGraphic | undefined => all.find((g) => g.key === key);

// The names under which the engine draws a picture of one (`look_stills`).
export const graphicStill = (key: string, style?: string | null): string =>
  [GRAPHIC, key, style].filter(Boolean).join("/");
export const assetStill = (id: string): string => `asset/${id}`;
