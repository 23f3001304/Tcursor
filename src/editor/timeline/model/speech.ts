import type { EditOp } from "../../../shared/edit";
import { clipOf, outOf, type TimeMap } from "../../../shared/math/remap";
import { longMs } from "../../../shared/sound/speech";
import { SPEECH, type Speech } from "../../../shared/sound/types";
import { oneOp } from "./blockOps";
import type { Block } from "./blocks";

export const PAUSE_MS = 500;

// Lays what was said on the timeline, one block after another. It begins at `at`, or after what is being said there.
export function speechOp(
  said: readonly Speech[],
  at: number,
  blocks: readonly Block[],
  map: TimeMap,
): EditOp | null {
  const there = blocks.filter((b) => b.kind === "voice").sort((a, b) => a.s - b.s);
  let from = outOf(map, at);
  for (const b of there) {
    const [s, e] = [outOf(map, b.s), outOf(map, b.e)];
    if (from >= s && from < e + PAUSE_MS) from = e + PAUSE_MS;
  }
  return oneOp(
    said.map((speech): EditOp => {
      const start_ms = clipOf(map, from);
      from += longMs(speech) + PAUSE_MS;
      return { op: "add_sound", kind: SPEECH, start_ms, end_ms: start_ms, speech };
    }),
  );
}
