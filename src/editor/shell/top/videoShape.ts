import type { Aspect } from "../../../shared/edit";
import type { MenuItem } from "../../menu/types";

const SHAPES: { value: Aspect; label: string; more: string }[] = [
  { value: "source", label: "As recorded", more: "" },
  { value: "wide_16x9", label: "Wide", more: "16:9" },
  { value: "square_1x1", label: "Square", more: "1:1" },
  { value: "vertical_9x16", label: "Tall", more: "9:16" },
  { value: "classic_4x3", label: "Classic", more: "4:3" },
];

export const shapeName = (a: Aspect): string => {
  const s = SHAPES.find((x) => x.value === a)!;
  return s.more || "Original";
};

export const shapeItems = (now: Aspect, set: (a: Aspect) => void): MenuItem[] =>
  SHAPES.map((s) => ({
    label: s.label,
    more: s.more || undefined,
    on: s.value === now,
    run: () => set(s.value),
  }));
