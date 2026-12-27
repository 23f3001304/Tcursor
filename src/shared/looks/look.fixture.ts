import type { Look } from "./types";

export const look = (
  id: string,
  key: string,
  start_ms: number,
  end_ms: number,
  over: Partial<Look> = {},
): Look => ({
  id,
  look: key,
  start_ms,
  end_ms,
  whole: false,
  strength: 0.6,
  layer: 0,
  ...over,
});
