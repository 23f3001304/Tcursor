import type { Block } from "../model/blocks";

const NEAR = 50;
const SKIPPED = new Set(["caption"]);

export function nextStop(blocks: readonly Block[], dur: number, t: number, by: 1 | -1): number | null {
  const all = blocks.flatMap((b) => {
    if (SKIPPED.has(b.kind)) return [];
    return b.kind === "trim" ? [b.s > 0 ? b.s : b.e] : [b.s];
  });
  const stops = [...new Set([0, ...all, dur])].sort((a, b) => a - b);
  const beyond = stops.filter((s) => (by > 0 ? s > t + NEAR : s < t - NEAR));
  return (by > 0 ? beyond[0] : beyond[beyond.length - 1]) ?? null;
}
