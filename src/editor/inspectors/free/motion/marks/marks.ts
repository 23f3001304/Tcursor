import type { Mark, Shape } from "../../../../../shared/words/types";
import { MARK } from "../../../../../shared/words/words";
import { labelIn, MARKS } from "../../model/options";

const BESIDE: Partial<Mark> = { x: "w / 2 + 0.6", wide: "0.7", high: "0.7", front: true };
const AROUND: Partial<Mark> = { wide: "w + 0.8", high: "h + 0.6" };
const UNDER: Partial<Mark> = { y: "h / 2 + 0.15", rim: "0.08" };

// How each shape begins, so that there is something to see at once.
const FIRST: Record<Shape, Partial<Mark>> = {
  box: { ...AROUND, round: "0.3", tones: ["#2f7bff"] },
  ring: { ...AROUND, rim: "0.06" },
  scribble: { ...AROUND, rim: "0.06", front: true },
  corners: { ...AROUND, rim: "0.06" },
  line: UNDER,
  wave: { ...UNDER, high: "0.16" },
  tick: { ...BESIDE, rim: "0.12" },
  cross: { ...BESIDE, rim: "0.12" },
  arrow: { ...BESIDE, x: "w / 2 + 0.9", wide: "1", high: "0", rim: "0.1" },
  hand: BESIDE,
};

export const newMark = (shape: Shape): Mark => ({ ...MARK, shape, ...FIRST[shape] });
export const nameOfMark = (m: Mark): string => labelIn(MARKS, m.shape);
