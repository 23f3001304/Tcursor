import { GRAPHICS } from "../../../../shared/art/ready";

// Every ready-made graphic, to put it in the place of another one.
export const SWAPS = GRAPHICS.map((g) => ({
  value: g.key,
  label: g.name,
  title: g.say,
}));
