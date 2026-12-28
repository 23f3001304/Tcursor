import { GRAPHIC_GROUPS } from "../../../shared/art/ready";
import { GRAPHIC_THINGS } from "../../timeline/model/graphicThings";
import type { Thing } from "../../timeline/model/things";

export type GraphicShelf = "yours" | "style" | "photos" | (typeof GRAPHIC_GROUPS)[number]["key"];

export const GRAPHIC_SHELVES: readonly { value: GraphicShelf; label: string }[] = [
  { value: "yours", label: "Yours" },
  { value: "style", label: "Style" },
  ...GRAPHIC_GROUPS.map((g) => ({ value: g.key, label: g.name })),
  { value: "photos", label: "Photos" },
];

export const thingsOn = (label: string): Thing[] => GRAPHIC_THINGS.filter((t) => t.hint === label);
